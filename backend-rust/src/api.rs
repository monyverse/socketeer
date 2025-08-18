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
use crate::mock_data::MockDataService;

#[derive(Clone)]
pub struct ApiServer {
    services: Arc<Services>,
    config: ApiConfig,
    full_config: Config,
    metrics: Arc<Metrics>,
    auth_middleware: Arc<AuthMiddleware>,
    session_manager: Arc<SessionManager>,
    mock_data: Arc<MockDataService>,
}

impl ApiServer {
    pub async fn new(
        services: Arc<Services>,
        config: ApiConfig,
        full_config: Config,
        metrics: Arc<Metrics>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // Initialize Redis connection for session management - temporarily disabled
        // let redis_client = redis::Client::open(full_config.redis.url.clone())?;
        // let redis_manager = redis::aio::ConnectionManager::new(redis_client).await?;
        
        // TODO: Fix Redis connection - temporarily disabled
        // let redis_client = redis::Client::open("redis://127.0.0.1:6379")?;
        // let redis_manager = redis::aio::ConnectionManager::new(redis_client).await?;
        
        // Initialize Redis connection for session management
        let redis_client = redis::Client::open(full_config.redis.url.as_str())?;
        let redis_manager = redis::aio::ConnectionManager::new(redis_client).await?;
        
        // Initialize authentication middleware
        let auth_middleware = Arc::new(AuthMiddleware::new(full_config.clone()));
        
        // Initialize session manager - temporarily disabled
        // let session_manager = Arc::new(SessionManager::new(full_config.clone(), redis_manager));
        
        // TODO: Fix session manager - temporarily using dummy
        let session_manager = Arc::new(SessionManager::new(full_config.clone(), redis_manager));

        // Initialize mock data service
        let mock_data = Arc::new(MockDataService::new());

        Ok(Self {
            services,
            config,
            full_config,
            metrics,
            auth_middleware,
            session_manager,
            mock_data,
        })
    }

    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        // For Cloud Run, bind to 0.0.0.0 and use PORT environment variable
        let port = std::env::var("PORT")
            .unwrap_or_else(|_| self.config.port.to_string())
            .parse::<u16>()
            .unwrap_or(self.config.port);
        
        let addr = format!("0.0.0.0:{}", port);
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
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let markets = state.mock_data.get_markets();
    (StatusCode::OK, Json(json!({"markets": markets})))
}

async fn get_orderbook(
    axum::extract::Path(market): axum::extract::Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let orderbook = state.mock_data.get_orderbook(&market);
    (StatusCode::OK, Json(orderbook))
}

async fn get_trades(
    axum::extract::Path(market): axum::extract::Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let trades = state.mock_data.get_trades(&market);
    (StatusCode::OK, Json(json!({"market": market, "trades": trades})))
}

async fn get_ticker(
    axum::extract::Path(market): axum::extract::Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let ticker = state.mock_data.get_ticker(&market);
    (StatusCode::OK, Json(ticker))
}

// Trading handlers
async fn create_order(
    State(state): State<Arc<ApiServer>>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extract order details from payload
    let market = payload["market"].as_str().unwrap_or("BTC-USD");
    let side = payload["side"].as_str().unwrap_or("buy");
    let order_type = payload["order_type"].as_str().unwrap_or("limit");
    let size = payload["size"].as_str().unwrap_or("0.1");
    let price = payload["price"].as_str().unwrap_or("45000.00");
    
    // For demo purposes, use a default user ID
    let user_id = "user_123";
    
    let result = state.mock_data.create_order(user_id, market, side, order_type, size, price);
    (StatusCode::CREATED, Json(result))
}

async fn get_orders(
    State(state): State<Arc<ApiServer>>,
    request: axum::extract::Request,
) -> impl IntoResponse {
    // Extract user claims from request extensions
    match crate::middleware::extract_claims(&request) {
        Ok(claims) => {
            let orders = state.mock_data.get_orders(&claims.user_id.to_string());
            (StatusCode::OK, Json(json!({
                "orders": orders,
                "user_id": claims.user_id
            })))
        }
        Err(_) => {
            // For demo purposes, return orders for default user
            let orders = state.mock_data.get_orders("user_123");
            (StatusCode::OK, Json(json!({
                "orders": orders,
                "user_id": "user_123"
            })))
        }
    }
}

async fn cancel_order(
    axum::extract::Path(order_id): axum::extract::Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    match state.mock_data.cancel_order(&order_id) {
        Some(result) => (StatusCode::OK, Json(result)),
        None => (StatusCode::NOT_FOUND, Json(json!({"error": "Order not found"})))
    }
}

async fn get_user_trades(
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let trades = state.mock_data.get_user_trades("user_123");
    (StatusCode::OK, Json(json!({"trades": trades})))
}

// Account handlers
async fn get_accounts(
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let accounts = state.mock_data.get_accounts();
    (StatusCode::OK, Json(json!({"accounts": accounts})))
}

async fn get_balance(
    axum::extract::Path(currency): axum::extract::Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    match state.mock_data.get_balance(&currency) {
        Some(balance) => (StatusCode::OK, Json(balance)),
        None => (StatusCode::NOT_FOUND, Json(json!({"error": "Currency not found"})))
    }
}

async fn get_deposits(
    axum::extract::Path(currency): axum::extract::Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let deposits = state.mock_data.get_deposits(&currency);
    (StatusCode::OK, Json(json!({"currency": currency, "deposits": deposits})))
}

async fn get_withdraws(
    axum::extract::Path(currency): axum::extract::Path<String>,
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let withdraws = state.mock_data.get_withdraws(&currency);
    (StatusCode::OK, Json(json!({"currency": currency, "withdraws": withdraws})))
}

// User handlers
async fn get_profile(
    State(state): State<Arc<ApiServer>>,
    request: axum::extract::Request,
) -> impl IntoResponse {
    // Extract user claims from request extensions
    match crate::middleware::extract_claims(&request) {
        Ok(claims) => {
            match state.mock_data.get_user_profile(&claims.user_id.to_string()) {
                Some(profile) => (StatusCode::OK, Json(json!({"user": profile}))),
                None => (StatusCode::NOT_FOUND, Json(json!({"error": "User profile not found"})))
            }
        }
        Err(_) => {
            // For demo purposes, return default user profile
            match state.mock_data.get_user_profile("user_123") {
                Some(profile) => (StatusCode::OK, Json(json!({"user": profile}))),
                None => (StatusCode::NOT_FOUND, Json(json!({"error": "User profile not found"})))
            }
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
    State(state): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let api_keys = state.mock_data.get_api_keys();
    (StatusCode::OK, Json(json!({"api_keys": api_keys})))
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
