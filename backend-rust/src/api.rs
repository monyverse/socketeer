use axum::{
    routing::{get, post, delete},
    Router, extract::State, Json, http::StatusCode,
    response::IntoResponse,
    extract::ws::{WebSocket, WebSocketUpgrade},
    response::Response,
    extract::Request,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use serde_json::json;

use crate::config::{ApiConfig, Config};
use crate::services::Services;
use crate::monitoring::Metrics;
use crate::middleware::{AuthMiddleware, auth_middleware};
use crate::session::SessionManager;

#[derive(Clone)]
pub struct ApiServer {
    services: Arc<Services>,
    config: ApiConfig,
    full_config: Config,
    metrics: Arc<Metrics>,
    auth_middleware: Arc<AuthMiddleware>,
    session_manager: Arc<SessionManager>,
}

impl ApiServer {
    pub async fn new(
        services: Arc<Services>,
        config: ApiConfig,
        full_config: Config,
        metrics: Arc<Metrics>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // Initialize Redis connection for session management
        let redis_client = redis::Client::open(full_config.redis.url.clone())?;
        let redis_manager = redis::aio::ConnectionManager::new(redis_client).await?;
        
        // Initialize authentication middleware
        let auth_middleware = Arc::new(AuthMiddleware::new(full_config.clone()));
        
        // Initialize session manager
        let session_manager = Arc::new(SessionManager::new(full_config.clone(), redis_manager));

        Ok(Self {
            services,
            config,
            full_config,
            metrics,
            auth_middleware,
            session_manager,
        })
    }

    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        let addr = format!("{}:{}", self.config.host, self.config.port);
        tracing::info!("API server starting on {}", addr);

        let app = self.create_router();

        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;

        Ok(())
    }

    fn create_router(&self) -> Router {
        let cors = CorsLayer::permissive();
        let state = Arc::new(self.clone());

        Router::new()
            // Health check
            .route("/health", get(health_check))
            .route("/health/db", get(db_health_check))
            
            // API v2 routes
            .nest("/api/v2", self.create_api_v2_router())
            
            // WebSocket routes
            .route("/ws", get(ws_handler))
            .route("/ws/market-data", get(market_data_ws))
            
            // Middleware
            .layer(cors)
            .layer(TraceLayer::new_for_http())
            .layer(axum::middleware::from_fn_with_state(
                self.auth_middleware.clone(),
                auth_middleware,
            ))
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
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement market listing
    (StatusCode::OK, Json(json!({"markets": []})))
}

async fn get_orderbook(
    axum::extract::Path(market): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement orderbook retrieval
    (StatusCode::OK, Json(json!({"market": market, "bids": [], "asks": []})))
}

async fn get_trades(
    axum::extract::Path(market): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement trade history
    (StatusCode::OK, Json(json!({"market": market, "trades": []})))
}

async fn get_ticker(
    axum::extract::Path(market): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement ticker data
    (StatusCode::OK, Json(json!({"market": market, "last_price": "0", "volume": "0"})))
}

// Trading handlers
async fn create_order(
    State(_state): State<Arc<ApiServer>>,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // TODO: Implement order creation
    (StatusCode::CREATED, Json(json!({"order_id": "placeholder", "status": "pending"})))
}

async fn get_orders(
    State(state): State<Arc<ApiServer>>,
    request: axum::extract::Request,
) -> impl IntoResponse {
    // Extract user claims from request extensions
    match crate::middleware::extract_claims(&request) {
        Ok(claims) => {
            // TODO: Implement order listing with user filtering
            (StatusCode::OK, Json(json!({
                "orders": [],
                "user_id": claims.user_id
            })))
        }
        Err(_) => {
            (StatusCode::UNAUTHORIZED, Json(json!({"error": "User not authenticated"})))
        }
    }
}

async fn cancel_order(
    axum::extract::Path(order_id): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement order cancellation
    (StatusCode::OK, Json(json!({"order_id": order_id, "status": "cancelled"})))
}

async fn get_user_trades(
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement user trade history
    (StatusCode::OK, Json(json!({"trades": []})))
}

// Account handlers
async fn get_accounts(
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement account listing
    (StatusCode::OK, Json(json!({"accounts": []})))
}

async fn get_balance(
    axum::extract::Path(currency): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement balance retrieval
    (StatusCode::OK, Json(json!({"currency": currency, "balance": "0", "locked": "0"})))
}

async fn get_deposits(
    axum::extract::Path(currency): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement deposit history
    (StatusCode::OK, Json(json!({"currency": currency, "deposits": []})))
}

async fn get_withdraws(
    axum::extract::Path(currency): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement withdrawal history
    (StatusCode::OK, Json(json!({"currency": currency, "withdraws": []})))
}

// User handlers
async fn get_profile(
    State(state): State<Arc<ApiServer>>,
    request: axum::extract::Request,
) -> impl IntoResponse {
    // Extract user claims from request extensions
    match crate::middleware::extract_claims(&request) {
        Ok(claims) => {
            (StatusCode::OK, Json(json!({
                "user": {
                    "id": claims.user_id,
                    "email": claims.email,
                    "risk_level": claims.risk_level,
                    "permissions": claims.permissions
                }
            })))
        }
        Err(_) => {
            (StatusCode::UNAUTHORIZED, Json(json!({"error": "User not authenticated"})))
        }
    }
}

async fn update_profile(
    State(_state): State<Arc<ApiServer>>,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // TODO: Implement profile update
    (StatusCode::OK, Json(json!({"status": "updated"})))
}

async fn get_api_keys(
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement API key listing
    (StatusCode::OK, Json(json!({"api_keys": []})))
}

async fn create_api_key(
    State(_state): State<Arc<ApiServer>>,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // TODO: Implement API key creation
    (StatusCode::CREATED, Json(json!({"api_key": "placeholder", "api_secret": "placeholder"})))
}

async fn delete_api_key(
    axum::extract::Path(_key_id): axum::extract::Path<String>,
    State(_state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    // TODO: Implement API key deletion
    (StatusCode::OK, Json(json!({"status": "deleted"})))
}
