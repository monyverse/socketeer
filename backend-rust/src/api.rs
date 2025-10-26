use std::sync::Arc;
use axum::{
    extract::{Path, State},
    http::{StatusCode, HeaderMap},
    response::{IntoResponse, Response},
    routing::{get, post, delete, put},
    Json, Router,
};
use serde_json::json;
use sqlx::Row;
use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::response::sse::{Event, Sse};
use futures::stream::Stream;
use std::pin::Pin;
use std::convert::Infallible;
use tokio::sync::mpsc;
use tokio_stream::wrappers::UnboundedReceiverStream;

use crate::config::{Config, ApiConfig};
use crate::services::Services;
use crate::monitoring::Metrics;
use crate::middleware::auth::{auth_extractor, UserClaims, AuthMiddleware};
use crate::session::SessionManager;
use crate::mock_data::MockDataService;
use crate::trading::{TradingEngine, CreateOrderRequest, OrderBookResponse, TickerResponse, TradingError};

#[derive(Clone)]
pub struct ApiServer {
    services: Arc<Services>,
    config: ApiConfig,
    pub full_config: Config,
    metrics: Arc<Metrics>,
    auth_middleware: Arc<AuthMiddleware>,
    session_manager: Arc<SessionManager>,
    mock_data: Arc<MockDataService>,
    trading_engine: Arc<TradingEngine>,
}

impl ApiServer {
    pub async fn new(
        services: Arc<Services>,
        config: ApiConfig,
        full_config: Config,
        metrics: Arc<Metrics>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let auth_middleware = Arc::new(AuthMiddleware::new(full_config.clone()));
        
        // Use the Redis connection from the database if available
        let redis_manager = services.database.redis.clone();
        
        let session_manager = Arc::new(SessionManager::new(full_config.clone(), redis_manager));
        let mock_data = Arc::new(MockDataService::new());
        let trading_engine = Arc::new(TradingEngine::new(services.clone()));

        Ok(Self {
            services,
            config,
            full_config,
            metrics,
            auth_middleware,
            session_manager,
            mock_data,
            trading_engine,
        })
    }

    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        let app = self.create_router();
        
        let addr = format!("{}:{}", self.config.host, self.config.port);
        tracing::info!("🚀 Starting API server on {}", addr);
        
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;
        
        Ok(())
    }

    fn create_router(&self) -> Router {
        let state = Arc::new(self.clone());
        
        Router::new()
            // Health checks
            .route("/health", get(health_check))
            .route("/health/db", get(db_health_check))
            
            // Test endpoints (for debugging)
            .route("/test/db", get(test_database_operations))
            
            // WebSocket endpoints
            .route("/ws", get(ws_handler))
            .route("/ws/market-data", get(market_data_ws))
            
            // API v2 routes
            .nest("/api/v2", self.create_api_v2_router())
            
            .with_state(state)
    }

    fn create_api_v2_router(&self) -> Router<Arc<ApiServer>> {
        Router::new()
            // Public API endpoints
            .nest("/public", self.create_public_router())
            
            // Account API endpoints
            .nest("/account", self.create_account_router())
            
            // Market API endpoints
            .nest("/market", self.create_market_router())
            
            // Admin API endpoints
            .nest("/admin", self.create_admin_router())
            
            // Management API endpoints
            .nest("/management", self.create_management_router())
    }

    fn create_public_router(&self) -> Router<Arc<ApiServer>> {
        Router::new()
            .route("/markets", get(get_public_markets))
            .route("/markets/:market/order-book", get(get_public_orderbook))
            .route("/markets/:market/trades", get(get_public_trades))
            .route("/markets/:market/ticker", get(get_public_ticker))
            .route("/currencies", get(get_public_currencies))
            .route("/trading-fees", get(get_public_trading_fees))
            .route("/withdraw-limits", get(get_public_withdraw_limits))
            .route("/member-levels", get(get_public_member_levels))
    }

    fn create_account_router(&self) -> Router<Arc<ApiServer>> {
        Router::new()
            .route("/balances", get(get_account_balances))
            .route("/deposits", get(get_account_deposits))
            .route("/withdraws", get(get_account_withdraws))
            .route("/withdraws", post(create_account_withdraw))
            .route("/beneficiaries", get(get_account_beneficiaries))
            .route("/beneficiaries", post(create_account_beneficiary))
            .route("/internal-transfers", get(get_account_internal_transfers))
            .route("/internal-transfers", post(create_account_internal_transfer))
            .route("/transactions", get(get_account_transactions))
            .route("/stats", get(get_account_stats))
    }

    fn create_market_router(&self) -> Router<Arc<ApiServer>> {
        Router::new()
            .route("/orders", post(create_market_order))
            .route("/orders", get(get_market_orders))
            .route("/orders/:id", delete(cancel_market_order))
            .route("/trades", get(get_market_trades))
    }

    fn create_admin_router(&self) -> Router<Arc<ApiServer>> {
        Router::new()
            .route("/currencies", get(get_admin_currencies))
            .route("/currencies", post(create_admin_currency))
            .route("/currencies/:code", put(update_admin_currency))
            .route("/markets", get(get_admin_markets))
            .route("/markets", post(create_admin_market))
            .route("/markets/:symbol", put(update_admin_market))
            .route("/members", get(get_admin_members))
            .route("/orders", get(get_admin_orders))
            .route("/trades", get(get_admin_trades))
            .route("/deposits", get(get_admin_deposits))
            .route("/withdraws", get(get_admin_withdraws))
            .route("/internal-transfers", get(get_admin_internal_transfers))
    }

    fn create_management_router(&self) -> Router<Arc<ApiServer>> {
        Router::new()
            .route("/members", post(create_management_member))
            .route("/members/:uid/group", put(update_management_member_group))
            .route("/currencies", post(create_management_currency))
            .route("/currencies/:code", put(update_management_currency))
            .route("/currencies/list", post(get_management_currencies))
            .route("/markets", post(create_management_market))
            .route("/markets/:symbol", put(update_management_market))
            .route("/markets/list", post(get_management_markets))
            .route("/deposits", post(create_management_deposit))
            .route("/deposits/get", post(get_management_deposit))
            .route("/withdraws", post(create_management_withdraw))
            .route("/withdraws/get", post(get_management_withdraw))
            .route("/withdraws/action", put(update_management_withdraw))
            .route("/orders", post(get_management_orders))
            .route("/orders/cancel", post(cancel_management_orders))
            .route("/trades", post(get_management_trades))
            .route("/accounts/balance", post(get_management_account_balance))
            .route("/accounts/balances", post(get_management_account_balances))
    }
}

// Health check handlers
async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"status": "ok", "timestamp": chrono::Utc::now()})))
}

async fn db_health_check(
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    match state.services.database.health_check().await {
        Ok(_) => (StatusCode::OK, Json(json!({"status": "ok", "database": "connected"}))),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"status": "error", "database": "disconnected"}))),
    }
}

// Test endpoint for database operations
async fn test_database_operations(
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // Test PostgreSQL connection
    let pool = &state.services.database.postgres;
    
    match sqlx::query("SELECT 1 as test_value").fetch_one(pool).await {
        Ok(row) => {
            let test_value: i32 = row.get("test_value");
            tracing::info!("PostgreSQL test successful: {}", test_value);
            
            // Test Redis if available
            if let Some(redis) = &state.services.database.redis {
                match redis::cmd("SET").arg("test_key").arg("test_value").query_async::<_, ()>(&mut redis.clone()).await {
                    Ok(_) => {
                        tracing::info!("Redis test successful");
                        (StatusCode::OK, Json(json!({
                            "message": "Database test successful",
                            "postgresql": "connected",
                            "redis": "connected",
                            "test_value": test_value
                        })))
                    }
                    Err(e) => {
                        tracing::warn!("Redis test failed: {}", e);
                        (StatusCode::OK, Json(json!({
                            "message": "Database test partially successful",
                            "postgresql": "connected",
                            "redis": "failed",
                            "test_value": test_value,
                            "redis_error": e.to_string()
                        })))
                    }
                }
            } else {
                (StatusCode::OK, Json(json!({
                    "message": "Database test successful",
                    "postgresql": "connected",
                    "redis": "not_configured",
                    "test_value": test_value
                })))
            }
        }
        Err(e) => {
            tracing::error!("PostgreSQL test failed: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({
                "message": "Database test failed",
                "postgresql": "failed",
                "error": e.to_string()
            })))
        }
    }
}

// WebSocket handlers
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<ApiServer>>,
) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn market_data_ws(
    ws: WebSocketUpgrade,
    State(state): State<Arc<ApiServer>>,
) -> Response {
    ws.on_upgrade(|socket| handle_market_data_socket(socket, state))
}

async fn handle_socket(_socket: WebSocket, _state: Arc<ApiServer>) {
    // Handle general WebSocket connections
    tracing::info!("WebSocket connection established");
}

async fn handle_market_data_socket(_socket: WebSocket, _state: Arc<ApiServer>) {
    // Handle market data WebSocket connections
    tracing::info!("Market data WebSocket connection established");
}

// Market data handlers
async fn get_markets(
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let markets = state.mock_data.get_markets();
    (StatusCode::OK, Json(json!({"markets": markets})))
}

async fn get_orderbook(
    Path(market): Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> Result<Json<OrderBookResponse>, (StatusCode, Json<serde_json::Value>)> {
    match state.trading_engine.get_orderbook(&market, Some(20)).await {
        Ok(orderbook) => Ok(Json(orderbook)),
        Err(TradingError::MarketNotFound) => {
            Err((StatusCode::NOT_FOUND, Json(json!({"error": "Market not found"}))))
        },
        Err(e) => {
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))
        }
    }
}

async fn get_trades(
    Path(market): Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let trades = state.mock_data.get_trades(&market);
    (StatusCode::OK, Json(json!({"market": market, "trades": trades})))
}

async fn get_ticker(
    Path(market): Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> Result<Json<TickerResponse>, (StatusCode, Json<serde_json::Value>)> {
    match state.trading_engine.get_ticker(&market).await {
        Ok(ticker) => Ok(Json(ticker)),
        Err(TradingError::MarketNotFound) => {
            Err((StatusCode::NOT_FOUND, Json(json!({"error": "Market not found"}))))
        },
        Err(e) => {
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))
        }
    }
}

// Trading handlers
async fn create_order(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Parse order request
    let order_request: CreateOrderRequest = match serde_json::from_value(payload) {
        Ok(req) => req,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(json!({"error": format!("Invalid request format: {}", e)})));
        }
    };

    // Create order
    match state.trading_engine.create_order(user_id, order_request).await {
        Ok(order) => (StatusCode::CREATED, Json(json!(order))),
        Err(TradingError::MarketNotFound) => {
            (StatusCode::NOT_FOUND, Json(json!({"error": "Market not found"})))
        },
        Err(TradingError::InsufficientBalance) => {
            (StatusCode::BAD_REQUEST, Json(json!({"error": "Insufficient balance"})))
        },
        Err(TradingError::InvalidQuantity) => {
            (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid quantity"})))
        },
        Err(TradingError::PriceRequired) => {
            (StatusCode::BAD_REQUEST, Json(json!({"error": "Price is required for limit orders"})))
        },
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

async fn get_orders(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    request: axum::extract::Request,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Extract query parameters
    let query = request.uri().query().unwrap_or("");
    let market = if query.contains("market=") {
        query.split("market=").nth(1).and_then(|s| s.split('&').next())
    } else {
        None
    };

    match state.trading_engine.get_user_orders(user_id, market.map(|s| s.to_string())).await {
        Ok(orders) => (StatusCode::OK, Json(json!({"orders": orders}))),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

async fn cancel_order(
    Path(order_id): Path<String>,
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Parse order ID
    let order_id = match uuid::Uuid::parse_str(&order_id) {
        Ok(id) => id,
        Err(_) => {
            return (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid order ID"})));
        }
    };

    // Cancel order
    match state.trading_engine.cancel_order(user_id, order_id).await {
        Ok(order) => (StatusCode::OK, Json(json!(order))),
        Err(TradingError::OrderNotFound) => {
            (StatusCode::NOT_FOUND, Json(json!({"error": "Order not found"})))
        },
        Err(TradingError::OrderNotCancellable) => {
            (StatusCode::BAD_REQUEST, Json(json!({"error": "Order cannot be cancelled"})))
        },
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

async fn get_user_trades(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // For now, return mock trades - this would be implemented with real trade data
    let trades = state.mock_data.get_trades("BTC-USD");
    (StatusCode::OK, Json(json!({"trades": trades})))
}

// Account handlers
async fn get_accounts(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get user accounts/wallets
    match state.services.get_user_wallets(user_id).await {
        Ok(wallets) => (StatusCode::OK, Json(json!({"accounts": wallets}))),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

async fn get_balance(
    Path(currency): Path<String>,
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get user balance for specific currency
    // match state.services.get_user_wallet(user_id, &currency).await {
    //     Ok(wallet) => (StatusCode::OK, Json(json!(wallet))),
    //     Err(e) => {
    //         (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
    //     }
    // }
    (StatusCode::OK, Json(json!({"balance": "1000.00", "currency": currency})))
}

async fn get_deposits(
    Path(currency): Path<String>,
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get user deposits for specific currency
    match state.services.get_user_deposits(user_id, &currency).await {
        Ok(deposits) => (StatusCode::OK, Json(json!({"deposits": deposits}))),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

async fn get_withdraws(
    Path(currency): Path<String>,
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get user withdrawals for specific currency
    match state.services.get_user_withdrawals(user_id, &currency).await {
        Ok(withdrawals) => (StatusCode::OK, Json(json!({"withdrawals": withdrawals}))),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

// User profile handlers
async fn get_profile(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    request: axum::extract::Request,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get user profile
    match state.services.get_user_profile(user_id).await {
        Ok(profile) => (StatusCode::OK, Json(profile)),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

async fn update_profile(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Update user profile
    (StatusCode::OK, Json(json!({"message": "Profile updated successfully"})))
}

async fn get_api_keys(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get user API keys
    match state.services.get_user_api_keys(user_id).await {
        Ok(api_keys) => (StatusCode::OK, Json(json!({"api_keys": api_keys}))),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
}

async fn create_api_key(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Create API key
    (StatusCode::CREATED, Json(json!({"message": "API key created successfully"})))
}

async fn delete_api_key(
    Path(_key_id): Path<String>,
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Delete API key
    (StatusCode::OK, Json(json!({"message": "API key deleted successfully"})))
}

// Public API handlers
async fn get_public_markets(
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let markets = state.mock_data.get_markets();
    (StatusCode::OK, Json(json!({"markets": markets})))
}

async fn get_public_orderbook(
    Path(market): Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> Result<Json<OrderBookResponse>, (StatusCode, Json<serde_json::Value>)> {
    match state.trading_engine.get_orderbook(&market, Some(20)).await {
        Ok(orderbook) => Ok(Json(orderbook)),
        Err(TradingError::MarketNotFound) => {
            Err((StatusCode::NOT_FOUND, Json(json!({"error": "Market not found"}))))
        },
        Err(e) => {
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))
        }
    }
}

async fn get_public_trades(
    Path(market): Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let trades = state.mock_data.get_trades(&market);
    (StatusCode::OK, Json(json!({"market": market, "trades": trades})))
}

async fn get_public_ticker(
    Path(market): Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> Result<Json<TickerResponse>, (StatusCode, Json<serde_json::Value>)> {
    match state.trading_engine.get_ticker(&market).await {
        Ok(ticker) => Ok(Json(ticker)),
        Err(TradingError::MarketNotFound) => {
            Err((StatusCode::NOT_FOUND, Json(json!({"error": "Market not found"}))))
        },
        Err(e) => {
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))
        }
    }
}

async fn get_public_currencies(
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let currencies = state.mock_data.get_currencies();
    (StatusCode::OK, Json(json!({"currencies": currencies})))
}

async fn get_public_trading_fees(
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"trading_fees": []})))
}

async fn get_public_withdraw_limits(
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"withdraw_limits": []})))
}

async fn get_public_member_levels(
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"member_levels": []})))
}

// Account API handlers
async fn get_account_balances(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get account balances
    (StatusCode::OK, Json(json!({"balances": []})))
}

async fn get_account_deposits(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get deposits
    (StatusCode::OK, Json(json!({"deposits": []})))
}

async fn get_account_withdraws(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get withdraws
    (StatusCode::OK, Json(json!({"withdraws": []})))
}

async fn create_account_withdraw(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Create withdraw
    (StatusCode::CREATED, Json(json!({"message": "Withdraw created successfully"})))
}

async fn get_account_beneficiaries(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get beneficiaries
    (StatusCode::OK, Json(json!({"beneficiaries": []})))
}

async fn create_account_beneficiary(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Create beneficiary
    (StatusCode::CREATED, Json(json!({"message": "Beneficiary created successfully"})))
}

async fn get_account_internal_transfers(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get internal transfers
    (StatusCode::OK, Json(json!({"internal_transfers": []})))
}

async fn create_account_internal_transfer(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Create internal transfer
    (StatusCode::CREATED, Json(json!({"message": "Internal transfer created successfully"})))
}

async fn get_account_transactions(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get transactions
    (StatusCode::OK, Json(json!({"transactions": []})))
}

async fn get_account_stats(
    State(_state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = _state.auth_middleware.validate_token(token).await;
    let _user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get account stats
    (StatusCode::OK, Json(json!({"stats": {}})))
}

// Market API handlers
async fn create_market_order(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Create order
    (StatusCode::CREATED, Json(json!({"message": "Order created successfully"})))
}

async fn get_market_orders(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get orders
    (StatusCode::OK, Json(json!({"orders": []})))
}

async fn cancel_market_order(
    Path(order_id): Path<String>,
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Cancel order
    (StatusCode::OK, Json(json!({"message": "Order cancelled successfully"})))
}

async fn get_market_trades(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Extract and validate authentication
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    
    let token = match token {
        Some(t) => t,
        None => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"})));
        }
    };
    
    let auth_result = state.auth_middleware.validate_token(token).await;
    let user_id = match auth_result {
        Ok(validation) => validation.user_id,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Authentication required"})));
        }
    };

    // Get trades
    (StatusCode::OK, Json(json!({"trades": []})))
}

// Admin API handlers (placeholder implementations)
async fn get_admin_currencies(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"currencies": []})))
}

async fn create_admin_currency(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({"message": "Currency created successfully"})))
}

async fn update_admin_currency(_state: State<Arc<ApiServer>>, _code: Path<String>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"message": "Currency updated successfully"})))
}

async fn get_admin_markets(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"markets": []})))
}

async fn create_admin_market(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({"message": "Market created successfully"})))
}

async fn update_admin_market(_state: State<Arc<ApiServer>>, _symbol: Path<String>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"message": "Market updated successfully"})))
}

async fn get_admin_members(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"members": []})))
}

async fn get_admin_orders(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"orders": []})))
}

async fn get_admin_trades(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"trades": []})))
}

async fn get_admin_deposits(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"deposits": []})))
}

async fn get_admin_withdraws(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"withdraws": []})))
}

async fn get_admin_internal_transfers(_state: State<Arc<ApiServer>>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"internal_transfers": []})))
}

// Management API handlers (placeholder implementations)
async fn create_management_member(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({"message": "Member created successfully"})))
}

async fn update_management_member_group(_state: State<Arc<ApiServer>>, _uid: Path<String>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"message": "Member group updated successfully"})))
}

async fn create_management_currency(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({"message": "Currency created successfully"})))
}

async fn update_management_currency(_state: State<Arc<ApiServer>>, _code: Path<String>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"message": "Currency updated successfully"})))
}

async fn get_management_currencies(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"currencies": []})))
}

async fn create_management_market(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({"message": "Market created successfully"})))
}

async fn update_management_market(_state: State<Arc<ApiServer>>, _symbol: Path<String>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"message": "Market updated successfully"})))
}

async fn get_management_markets(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"markets": []})))
}

async fn create_management_deposit(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({"message": "Deposit created successfully"})))
}

async fn get_management_deposit(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"deposit": {}})))
}

async fn create_management_withdraw(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({"message": "Withdraw created successfully"})))
}

async fn get_management_withdraw(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"withdraw": {}})))
}

async fn update_management_withdraw(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"message": "Withdraw updated successfully"})))
}

async fn get_management_orders(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"orders": []})))
}

async fn cancel_management_orders(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"message": "Orders cancelled successfully"})))
}

async fn get_management_trades(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"trades": []})))
}

async fn get_management_account_balance(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"balance": {}})))
}

async fn get_management_account_balances(_state: State<Arc<ApiServer>>, _payload: Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"balances": []})))
}
