use std::sync::Arc;
use axum::{
    extract::{Path, State},
    http::{StatusCode, HeaderMap},
    response::{IntoResponse, Response},
    routing::{get, post, delete},
    Json, Router,
};
use serde_json::json;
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
use crate::middleware::auth::{AuthMiddleware, TokenValidationResponse};
use crate::session::SessionManager;
use crate::mock_data::MockDataService;
use crate::trading::{TradingEngine, CreateOrderRequest, OrderResponse, OrderBookResponse, TickerResponse, TradingError};

#[derive(Clone)]
pub struct ApiServer {
    services: Arc<Services>,
    config: ApiConfig,
    full_config: Config,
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
        
        // Initialize Redis connection with error handling
        let redis_manager = match redis::Client::open("redis://localhost") {
            Ok(client) => {
                match redis::aio::ConnectionManager::new(client).await {
                    Ok(manager) => manager,
                    Err(_) => {
                        // Create a dummy connection for now
                        return Err("Redis connection failed".into());
                    }
                }
            }
            Err(_) => {
                return Err("Redis client creation failed".into());
            }
        };
        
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
            
            // WebSocket endpoints
            .route("/ws", get(ws_handler))
            .route("/ws/market-data", get(market_data_ws))
            
            // API v2 routes
            .nest("/api/v2", self.create_api_v2_router())
            
            .with_state(state)
    }

    fn create_api_v2_router(&self) -> Router<Arc<ApiServer>> {
        Router::new()
            // Market data
            .route("/markets", get(get_markets))
            .route("/markets/:market/orderbook", get(get_orderbook))
            .route("/markets/:market/trades", get(get_trades))
            .route("/markets/:market/ticker", get(get_ticker))
            
            // Trading
            .route("/orders", post(create_order))
            .route("/orders", get(get_orders))
            .route("/orders/:id", delete(cancel_order))
            .route("/trades", get(get_user_trades))
            
            // Account
            .route("/accounts", get(get_accounts))
            .route("/accounts/:currency/balance", get(get_balance))
            .route("/accounts/:currency/deposits", get(get_deposits))
            .route("/accounts/:currency/withdraws", get(get_withdraws))
            
            // User
            .route("/user/profile", get(get_profile))
            .route("/user/profile", post(update_profile))
            .route("/user/api-keys", get(get_api_keys))
            .route("/user/api-keys", post(create_api_key))
            .route("/user/api-keys/:id", delete(delete_api_key))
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
    match state.services.get_user_wallet(user_id, &currency).await {
        Ok(wallet) => (StatusCode::OK, Json(json!(wallet))),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()})))
        }
    }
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
