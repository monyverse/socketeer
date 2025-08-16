use axum::{
    extract::{Path, State, WebSocketUpgrade},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

use crate::config::Config;
use crate::market_data::{MarketDataPublisher, Trade};
use crate::matching::{MatchingEngine, Order as MatchingOrder, OrderSide, OrderType, TimeInForce};
use crate::metrics::Metrics;
use crate::orderbook::{OrderBook, OrderBookSnapshot};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitOrderRequest {
    pub market: String,
    pub side: String,       // "buy" or "sell"
    pub order_type: String, // "market", "limit", "stop_loss", "take_profit"
    pub quantity: rust_decimal::Decimal,
    pub price: Option<rust_decimal::Decimal>,
    pub time_in_force: String, // "GTC", "IOC", "FOK"
    pub client_order_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitOrderResponse {
    pub order_id: String,
    pub client_order_id: Option<String>,
    pub status: String,
    pub filled_quantity: rust_decimal::Decimal,
    pub remaining_quantity: rust_decimal::Decimal,
    pub average_price: Option<rust_decimal::Decimal>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelOrderRequest {
    pub order_id: String,
    pub client_order_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelOrderResponse {
    pub order_id: String,
    pub status: String,
    pub cancelled_quantity: rust_decimal::Decimal,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickerResponse {
    pub market: String,
    pub last_price: rust_decimal::Decimal,
    pub bid: Option<rust_decimal::Decimal>,
    pub ask: Option<rust_decimal::Decimal>,
    pub high: rust_decimal::Decimal,
    pub low: rust_decimal::Decimal,
    pub volume: rust_decimal::Decimal,
    pub change: rust_decimal::Decimal,
    pub change_percent: rust_decimal::Decimal,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeResponse {
    pub id: String,
    pub market: String,
    pub price: rust_decimal::Decimal,
    pub quantity: rust_decimal::Decimal,
    pub side: String,
    pub timestamp: i64,
}

pub struct ApiServer {
    config: Config,
    metrics: Arc<Metrics>,
    orderbook: Arc<OrderBook>,
    matching_engine: Arc<MatchingEngine>,
    market_data_publisher: Arc<MarketDataPublisher>,
    order_sender: mpsc::UnboundedSender<MatchingOrder>,
}

impl ApiServer {
    pub fn new(
        config: Config,
        metrics: Arc<Metrics>,
        orderbook: Arc<OrderBook>,
        matching_engine: Arc<MatchingEngine>,
        market_data_publisher: Arc<MarketDataPublisher>,
        order_sender: mpsc::UnboundedSender<MatchingOrder>,
    ) -> Self {
        Self {
            config,
            metrics,
            orderbook,
            matching_engine,
            market_data_publisher,
            order_sender,
        }
    }

    pub fn router(self) -> Router {
        let state = Arc::new(self);

        Router::new()
            .route("/health", get(Self::health_check))
            .route("/orderbook/:market", get(Self::get_orderbook))
            .route("/depth/:market", get(Self::get_depth))
            .route("/ticker/:market", get(Self::get_ticker))
            .route("/trades/:market", get(Self::get_trades))
            .route("/orders", post(Self::submit_order))
            .route("/orders/:order_id", post(Self::cancel_order))
            .route("/ws/:market", get(Self::websocket_handler))
            .with_state(state)
    }

    async fn health_check() -> impl IntoResponse {
        Json(serde_json::json!({
            "status": "healthy",
            "timestamp": chrono::Utc::now().timestamp()
        }))
    }

    async fn get_orderbook(
        State(state): State<Arc<Self>>,
        Path(market): Path<String>,
    ) -> impl IntoResponse {
        let start = std::time::Instant::now();

        match state.orderbook.get_snapshot(&market) {
            Ok(snapshot) => {
                let duration = start.elapsed();
                state
                    .metrics
                    .record_api_request_time("get_orderbook", duration);

                Json(snapshot)
            }
            Err(e) => {
                error!("Failed to get orderbook for market {}: {}", market, e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({
                        "error": "Failed to get orderbook"
                    })),
                )
            }
        }
    }

    async fn get_depth(
        State(state): State<Arc<Self>>,
        Path(market): Path<String>,
    ) -> impl IntoResponse {
        let start = std::time::Instant::now();

        match state.orderbook.get_snapshot(&market) {
            Ok(snapshot) => {
                let depth = serde_json::json!({
                    "market": market,
                    "bids": snapshot.bids,
                    "asks": snapshot.asks,
                    "timestamp": snapshot.timestamp
                });

                let duration = start.elapsed();
                state.metrics.record_api_request_time("get_depth", duration);

                Json(depth)
            }
            Err(e) => {
                error!("Failed to get depth for market {}: {}", market, e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({
                        "error": "Failed to get depth"
                    })),
                )
            }
        }
    }

    async fn get_ticker(
        State(state): State<Arc<Self>>,
        Path(market): Path<String>,
    ) -> impl IntoResponse {
        let start = std::time::Instant::now();

        // Get best bid and ask
        let best_bid = state.orderbook.get_best_bid(&market).ok().flatten();
        let best_ask = state.orderbook.get_best_ask(&market).ok().flatten();

        // Calculate 24h stats (simplified - in production this would come from a database)
        let last_price = best_bid.unwrap_or(rust_decimal::Decimal::ZERO);
        let high = last_price; // Simplified
        let low = last_price; // Simplified
        let volume = rust_decimal::Decimal::ZERO; // Would come from database
        let change = rust_decimal::Decimal::ZERO; // Would come from database
        let change_percent = rust_decimal::Decimal::ZERO; // Would come from database

        let ticker = TickerResponse {
            market,
            last_price,
            bid: best_bid,
            ask: best_ask,
            high,
            low,
            volume,
            change,
            change_percent,
            timestamp: chrono::Utc::now().timestamp(),
        };

        let duration = start.elapsed();
        state
            .metrics
            .record_api_request_time("get_ticker", duration);

        Json(ticker)
    }

    async fn get_trades(
        State(state): State<Arc<Self>>,
        Path(market): Path<String>,
    ) -> impl IntoResponse {
        let start = std::time::Instant::now();

        // In a real implementation, this would fetch from a database
        // For now, return empty array
        let trades: Vec<TradeResponse> = Vec::new();

        let duration = start.elapsed();
        state
            .metrics
            .record_api_request_time("get_trades", duration);

        Json(trades)
    }

    async fn submit_order(
        State(state): State<Arc<Self>>,
        Json(request): Json<SubmitOrderRequest>,
    ) -> impl IntoResponse {
        let start = std::time::Instant::now();

        // Validate request
        if request.quantity <= rust_decimal::Decimal::ZERO {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid quantity"
                })),
            );
        }

        if request.order_type == "limit" && request.price.is_none() {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Price required for limit orders"
                })),
            );
        }

        // Parse order side
        let side = match request.side.as_str() {
            "buy" => OrderSide::Buy,
            "sell" => OrderSide::Sell,
            _ => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "error": "Invalid side"
                    })),
                );
            }
        };

        // Parse order type
        let order_type = match request.order_type.as_str() {
            "market" => OrderType::Market,
            "limit" => OrderType::Limit,
            "stop_loss" => OrderType::StopLoss,
            "take_profit" => OrderType::TakeProfit,
            _ => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "error": "Invalid order type"
                    })),
                );
            }
        };

        // Parse time in force
        let time_in_force = match request.time_in_force.as_str() {
            "GTC" => TimeInForce::GTC,
            "IOC" => TimeInForce::IOC,
            "FOK" => TimeInForce::FOK,
            _ => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "error": "Invalid time in force"
                    })),
                );
            }
        };

        // Create order
        let order = MatchingOrder {
            id: uuid::Uuid::new_v4().to_string(),
            market: request.market.clone(),
            side,
            order_type,
            quantity: request.quantity,
            price: request.price,
            time_in_force,
            client_order_id: request.client_order_id.clone(),
            user_id: "anonymous".to_string(), // Would come from authentication
            timestamp: chrono::Utc::now().timestamp(),
        };

        // Submit order to matching engine
        if let Err(e) = state.order_sender.send(order.clone()) {
            error!("Failed to submit order: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Failed to submit order"
                })),
            );
        }

        // Create response
        let response = SubmitOrderResponse {
            order_id: order.id.clone(),
            client_order_id: order.client_order_id.clone(),
            status: "accepted".to_string(),
            filled_quantity: rust_decimal::Decimal::ZERO,
            remaining_quantity: order.quantity,
            average_price: None,
            timestamp: order.timestamp,
        };

        let duration = start.elapsed();
        state
            .metrics
            .record_api_request_time("submit_order", duration);
        state.metrics.increment_orders_submitted();

        info!(
            "Order submitted: {} {} {} @ {:?}",
            order.id, order.side, order.quantity, order.price
        );

        (StatusCode::OK, Json(response))
    }

    async fn cancel_order(
        State(state): State<Arc<Self>>,
        Path(order_id): Path<String>,
        Json(request): Json<CancelOrderRequest>,
    ) -> impl IntoResponse {
        let start = std::time::Instant::now();

        // In a real implementation, this would send a cancellation message to the matching engine
        // For now, return a success response
        let response = CancelOrderResponse {
            order_id: order_id.clone(),
            status: "cancelled".to_string(),
            cancelled_quantity: rust_decimal::Decimal::ZERO, // Would be calculated
            timestamp: chrono::Utc::now().timestamp(),
        };

        let duration = start.elapsed();
        state
            .metrics
            .record_api_request_time("cancel_order", duration);
        state.metrics.increment_orders_cancelled();

        info!("Order cancelled: {}", order_id);

        (StatusCode::OK, Json(response))
    }

    async fn websocket_handler(
        State(state): State<Arc<Self>>,
        Path(market): Path<String>,
        ws: WebSocketUpgrade,
    ) -> impl IntoResponse {
        ws.on_upgrade(|socket| async move {
            // Handle WebSocket connection
            info!("WebSocket connection established for market: {}", market);

            // In a real implementation, this would:
            // 1. Authenticate the user
            // 2. Subscribe to market data for the specified market
            // 3. Send real-time updates
            // 4. Handle incoming messages (e.g., order submissions)

            // For now, just accept the connection
            let _ = socket;
        })
    }
}
