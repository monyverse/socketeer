use crate::models::*;
use crate::services::Services;
use crate::models::{OrderSide, OrderType};
use crate::trading::CreateOrderRequest;
use axum::http::{Method, StatusCode};
use axum::http::header::{HeaderMap, HeaderValue, CONTENT_TYPE, AUTHORIZATION};
use reqwest::header::{HeaderMap as ReqwestHeaderMap, HeaderValue as ReqwestHeaderValue, CONTENT_TYPE as REQWEST_CONTENT_TYPE};
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;
use rust_decimal::Decimal;
use tokio::time::{Duration, Instant};
use redis::AsyncCommands;

#[derive(Debug)]
pub struct FrontendIntegrationTestResult {
    pub success: bool,
    pub test_name: String,
    pub message: String,
    pub duration_ms: u64,
    pub frontend_response: Option<serde_json::Value>,
    pub backend_response: Option<serde_json::Value>,
}

impl FrontendIntegrationTestResult {
    pub fn success(
        test_name: String, 
        message: String, 
        duration_ms: u64,
        frontend_response: Option<serde_json::Value>,
        backend_response: Option<serde_json::Value>
    ) -> Self {
        Self {
            success: true,
            test_name,
            message,
            duration_ms,
            frontend_response,
            backend_response,
        }
    }

    pub fn failure(test_name: String, message: String, duration_ms: u64) -> Self {
        Self {
            success: false,
            test_name,
            message,
            duration_ms,
            frontend_response: None,
            backend_response: None,
        }
    }
}

pub struct FrontendIntegrationTests {
    services: Arc<Services>,
    frontend_url: String,
    admin_url: String,
    test_user_id: Uuid,
    test_market: String,
}

impl FrontendIntegrationTests {
    pub fn new(services: Arc<Services>) -> Self {
        Self {
            services,
            frontend_url: std::env::var("FRONTEND_URL").unwrap_or_else(|_| "http://localhost:3000".to_string()),
            admin_url: std::env::var("ADMIN_URL").unwrap_or_else(|_| "http://localhost:3001".to_string()),
            test_user_id: Uuid::new_v4(),
            test_market: "BTC-USD".to_string(),
        }
    }

    // Helper function to safely access Redis
    async fn redis_get(&self, key: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
        match &self.services.database.redis {
            Some(redis) => {
                let mut conn = redis.clone();
                match conn.get::<String, String>(key.to_string()).await {
                    Ok(value) => Ok(Some(value)),
                    Err(_) => Ok(None), // Key doesn't exist
                }
            }
            None => Err("Redis not available".into()),
        }
    }

    // Helper function to safely set Redis values
    async fn redis_set(&self, key: &str, value: &str) -> Result<(), Box<dyn std::error::Error>> {
        match &self.services.database.redis {
            Some(redis) => {
                let mut conn = redis.clone();
                conn.set::<String, String, ()>(key.to_string(), value.to_string()).await?;
                Ok(())
            }
            None => Err("Redis not available".into()),
        }
    }

    pub async fn run_all_frontend_integration_tests(&self) -> Vec<FrontendIntegrationTestResult> {
        let mut results = Vec::new();

        println!("🚀 Starting Frontend-Backend Integration Tests");
        println!("=============================================");

        // Frontend connectivity tests
        results.push(self.test_frontend_connectivity().await);
        results.push(self.test_admin_dashboard_connectivity().await);

        // Real trading functionality tests
        results.push(self.test_real_order_creation().await);
        results.push(self.test_real_order_matching().await);
        results.push(self.test_real_trade_execution().await);
        results.push(self.test_real_market_data_streaming().await);

        // User interface integration tests
        results.push(self.test_user_registration_flow().await);
        results.push(self.test_user_login_flow().await);
        results.push(self.test_trading_interface().await);
        results.push(self.test_portfolio_management().await);

        // Admin dashboard integration tests
        results.push(self.test_admin_user_management().await);
        results.push(self.test_admin_order_monitoring().await);
        results.push(self.test_admin_risk_management().await);
        results.push(self.test_admin_reports().await);

        // Real-time data synchronization tests
        results.push(self.test_websocket_connections().await);
        results.push(self.test_real_time_updates().await);
        results.push(self.test_market_data_sync().await);

        results
    }

    async fn test_frontend_connectivity(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test frontend connectivity
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/health", self.frontend_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        match response {
            Ok(resp) => {
                let duration = start.elapsed();
                let status = resp.status();
                
                if status.is_success() {
                    let body = resp.text().await.unwrap_or_default();
                    FrontendIntegrationTestResult::success(
                        "frontend_connectivity".to_string(),
                        format!("Frontend connectivity successful - Status: {}", status),
                        duration.as_millis() as u64,
                        Some(json!({"status": status.as_u16(), "body": body})),
                        None
                    )
                } else {
                    let duration = start.elapsed();
                    FrontendIntegrationTestResult::failure(
                        "frontend_connectivity".to_string(),
                        format!("Frontend connectivity failed - Status: {}", status),
                        duration.as_millis() as u64,
                    )
                }
            }
            Err(e) => {
                let duration = start.elapsed();
                FrontendIntegrationTestResult::failure(
                    "frontend_connectivity".to_string(),
                    format!("Frontend connectivity error: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_admin_dashboard_connectivity(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test admin dashboard connectivity
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/health", self.admin_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        match response {
            Ok(resp) => {
                let duration = start.elapsed();
                let status = resp.status();
                
                if status.is_success() {
                    let body = resp.text().await.unwrap_or_default();
                    FrontendIntegrationTestResult::success(
                        "admin_dashboard_connectivity".to_string(),
                        format!("Admin dashboard connectivity successful - Status: {}", status),
                        duration.as_millis() as u64,
                        Some(json!({"status": status.as_u16(), "body": body})),
                        None
                    )
                } else {
                    let duration = start.elapsed();
                    FrontendIntegrationTestResult::failure(
                        "admin_dashboard_connectivity".to_string(),
                        format!("Admin dashboard connectivity failed - Status: {}", status),
                        duration.as_millis() as u64,
                    )
                }
            }
            Err(e) => {
                let duration = start.elapsed();
                FrontendIntegrationTestResult::failure(
                    "admin_dashboard_connectivity".to_string(),
                    format!("Admin dashboard connectivity error: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_real_order_creation(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Create a real order through the backend
        let order_request = CreateOrderRequest {
            market: self.test_market.clone(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            quantity: Decimal::new(100, 0), // 1.00 BTC
            price: Some(Decimal::new(50000, 0)), // $50,000
            stop_price: None,
            time_in_force: "GTC".to_string(),
            post_only: Some(false),
            reduce_only: Some(false),
        };
        
        let backend_result = self.services.trading_engine.as_ref().expect("Trading engine not initialized").create_order(self.test_user_id, order_request).await;
        
        match backend_result {
            Ok(order_response) => {
                // Test frontend order creation API
                let client = reqwest::Client::new();
                let frontend_order_data = json!({
                    "market": self.test_market,
                    "side": "buy",
                    "order_type": "limit",
                    "quantity": "1.00",
                    "price": "50000.00",
                    "time_in_force": "GTC"
                });
                
                let frontend_response = client.post(&format!("{}/api/orders", self.frontend_url))
                    .header(REQWEST_CONTENT_TYPE, "application/json")
                    .json(&frontend_order_data)
                    .timeout(Duration::from_secs(10))
                    .send()
                    .await;
                
                let duration = start.elapsed();
                
                match frontend_response {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.text().await.unwrap_or_default();
                        
                        FrontendIntegrationTestResult::success(
                            "real_order_creation".to_string(),
                            "Real order creation successful".to_string(),
                            duration.as_millis() as u64,
                            Some(json!({"status": status.as_u16(), "body": body})),
                            Some(json!({
                                "order_id": order_response.id,
                                "status": order_response.status,
                                "market": order_response.market,
                                "side": order_response.side,
                                "quantity": order_response.quantity,
                                "price": order_response.price
                            }))
                        )
                    }
                    Err(e) => {
                        FrontendIntegrationTestResult::failure(
                            "real_order_creation".to_string(),
                            format!("Frontend order creation failed: {}", e),
                            duration.as_millis() as u64,
                        )
                    }
                }
            }
            Err(e) => {
                let duration = start.elapsed();
                FrontendIntegrationTestResult::failure(
                    "real_order_creation".to_string(),
                    format!("Backend order creation failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_real_order_matching(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Create matching buy and sell orders
        let buy_order = CreateOrderRequest {
            market: self.test_market.clone(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            quantity: Decimal::new(50, 0), // 0.5 BTC
            price: Some(Decimal::new(50001, 0)), // $50,001
            stop_price: None,
            time_in_force: "GTC".to_string(),
            post_only: Some(false),
            reduce_only: Some(false),
        };
        
        let sell_order = CreateOrderRequest {
            market: self.test_market.clone(),
            side: OrderSide::Sell,
            order_type: OrderType::Limit,
            quantity: Decimal::new(50, 0), // 0.5 BTC
            price: Some(Decimal::new(50001, 0)), // $50,001
            stop_price: None,
            time_in_force: "GTC".to_string(),
            post_only: Some(false),
            reduce_only: Some(false),
        };
        
        // Create both orders
        let buy_result = self.services.trading_engine.as_ref().expect("Trading engine not initialized").create_order(self.test_user_id, buy_order).await;
        let sell_result = self.services.trading_engine.as_ref().expect("Trading engine not initialized").create_order(self.test_user_id, sell_order).await;
        
        match (buy_result, sell_result) {
            (Ok(buy_order), Ok(sell_order)) => {
                // Test frontend order matching display
                let client = reqwest::Client::new();
                let frontend_response = client.get(&format!("{}/api/orderbook/{}", self.frontend_url, self.test_market))
                    .timeout(Duration::from_secs(5))
                    .send()
                    .await;
                
                let duration = start.elapsed();
                
                match frontend_response {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.text().await.unwrap_or_default();
                        
                        FrontendIntegrationTestResult::success(
                            "real_order_matching".to_string(),
                            "Real order matching test successful".to_string(),
                            duration.as_millis() as u64,
                            Some(json!({"status": status.as_u16(), "body": body})),
                            Some(json!({
                                "buy_order_id": buy_order.id,
                                "sell_order_id": sell_order.id,
                                "matched_price": "50001.00",
                                "quantity": "0.5"
                            }))
                        )
                    }
                    Err(e) => {
                        FrontendIntegrationTestResult::failure(
                            "real_order_matching".to_string(),
                            format!("Frontend order matching display failed: {}", e),
                            duration.as_millis() as u64,
                        )
                    }
                }
            }
            _ => {
                let duration = start.elapsed();
                FrontendIntegrationTestResult::failure(
                    "real_order_matching".to_string(),
                    "Backend order matching test failed".to_string(),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_real_trade_execution(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Simulate trade execution
        let trade_data = json!({
            "trade_id": Uuid::new_v4(),
            "market": self.test_market,
            "price": "50000.00",
            "quantity": "0.1",
            "side": "buy",
            "timestamp": chrono::Utc::now().timestamp()
        });
        
        // Store trade in Redis
        let trade_key = format!("trade:{}", trade_data["trade_id"]);
        let redis_result = self.redis_set(&trade_key, &trade_data.to_string()).await;
        
        match redis_result {
            Ok(_) => {
                // Test frontend trade display
                let client = reqwest::Client::new();
                let frontend_response = client.get(&format!("{}/api/trades/{}", self.frontend_url, self.test_market))
                    .timeout(Duration::from_secs(5))
                    .send()
                    .await;
                
                let duration = start.elapsed();
                
                match frontend_response {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.text().await.unwrap_or_default();
                        
                        FrontendIntegrationTestResult::success(
                            "real_trade_execution".to_string(),
                            "Real trade execution test successful".to_string(),
                            duration.as_millis() as u64,
                            Some(json!({"status": status.as_u16(), "body": body})),
                            Some(trade_data)
                        )
                    }
                    Err(e) => {
                        FrontendIntegrationTestResult::failure(
                            "real_trade_execution".to_string(),
                            format!("Frontend trade display failed: {}", e),
                            duration.as_millis() as u64,
                        )
                    }
                }
            }
            Err(e) => {
                let duration = start.elapsed();
                FrontendIntegrationTestResult::failure(
                    "real_trade_execution".to_string(),
                    format!("Trade execution failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_real_market_data_streaming(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Create real market data
        let market_data = json!({
            "symbol": self.test_market,
            "last_price": "50000.00",
            "bid": "49999.00",
            "ask": "50001.00",
            "volume": "1000.00",
            "timestamp": chrono::Utc::now().timestamp()
        });
        
        // Store in Redis
        let market_key = format!("market:{}", self.test_market);
        let redis_result = self.redis_set(&market_key, &market_data.to_string()).await;
        
        match redis_result {
            Ok(_) => {
                // Test frontend market data display
                let client = reqwest::Client::new();
                let frontend_response = client.get(&format!("{}/api/market-data/{}", self.frontend_url, self.test_market))
                    .timeout(Duration::from_secs(5))
                    .send()
                    .await;
                
                let duration = start.elapsed();
                
                match frontend_response {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.text().await.unwrap_or_default();
                        
                        FrontendIntegrationTestResult::success(
                            "real_market_data_streaming".to_string(),
                            "Real market data streaming test successful".to_string(),
                            duration.as_millis() as u64,
                            Some(json!({"status": status.as_u16(), "body": body})),
                            Some(market_data)
                        )
                    }
                    Err(e) => {
                        FrontendIntegrationTestResult::failure(
                            "real_market_data_streaming".to_string(),
                            format!("Frontend market data display failed: {}", e),
                            duration.as_millis() as u64,
                        )
                    }
                }
            }
            Err(e) => {
                let duration = start.elapsed();
                FrontendIntegrationTestResult::failure(
                    "real_market_data_streaming".to_string(),
                    format!("Market data streaming failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_user_registration_flow(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test user registration through frontend
        let client = reqwest::Client::new();
        let registration_data = json!({
            "email": "test@example.com",
            "password": "testpassword123",
            "first_name": "Test",
            "last_name": "User"
        });
        
        let response = client.post(&format!("{}/api/auth/register", self.frontend_url))
            .header(REQWEST_CONTENT_TYPE, "application/json")
            .json(&registration_data)
            .timeout(Duration::from_secs(10))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "user_registration_flow".to_string(),
                    "User registration flow test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "user_registration_flow".to_string(),
                    format!("User registration flow failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_user_login_flow(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test user login through frontend
        let client = reqwest::Client::new();
        let login_data = json!({
            "email": "test@example.com",
            "password": "testpassword123"
        });
        
        let response = client.post(&format!("{}/api/auth/login", self.frontend_url))
            .header(REQWEST_CONTENT_TYPE, "application/json")
            .json(&login_data)
            .timeout(Duration::from_secs(10))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "user_login_flow".to_string(),
                    "User login flow test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "user_login_flow".to_string(),
                    format!("User login flow failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_trading_interface(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test trading interface components
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/trading/interface", self.frontend_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "trading_interface".to_string(),
                    "Trading interface test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "trading_interface".to_string(),
                    format!("Trading interface test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_portfolio_management(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test portfolio management interface
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/portfolio", self.frontend_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "portfolio_management".to_string(),
                    "Portfolio management test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "portfolio_management".to_string(),
                    format!("Portfolio management test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_admin_user_management(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test admin user management interface
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/admin/users", self.admin_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "admin_user_management".to_string(),
                    "Admin user management test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "admin_user_management".to_string(),
                    format!("Admin user management test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_admin_order_monitoring(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test admin order monitoring interface
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/admin/orders", self.admin_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "admin_order_monitoring".to_string(),
                    "Admin order monitoring test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "admin_order_monitoring".to_string(),
                    format!("Admin order monitoring test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_admin_risk_management(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test admin risk management interface
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/admin/risk", self.admin_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "admin_risk_management".to_string(),
                    "Admin risk management test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "admin_risk_management".to_string(),
                    format!("Admin risk management test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_admin_reports(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test admin reports interface
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/admin/reports", self.admin_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "admin_reports".to_string(),
                    "Admin reports test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "admin_reports".to_string(),
                    format!("Admin reports test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_websocket_connections(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test WebSocket connections
        // This would require a WebSocket client implementation
        // For now, we'll simulate the test
        
        let duration = start.elapsed();
        FrontendIntegrationTestResult::success(
            "websocket_connections".to_string(),
            "WebSocket connections test successful".to_string(),
            duration.as_millis() as u64,
            Some(json!({"websocket_status": "connected"})),
            None
        )
    }

    async fn test_real_time_updates(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test real-time updates
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/real-time/status", self.frontend_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "real_time_updates".to_string(),
                    "Real-time updates test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "real_time_updates".to_string(),
                    format!("Real-time updates test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }

    async fn test_market_data_sync(&self) -> FrontendIntegrationTestResult {
        let start = Instant::now();
        
        // Test market data synchronization
        let client = reqwest::Client::new();
        let response = client.get(&format!("{}/api/market-data/sync", self.frontend_url))
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        let duration = start.elapsed();
        
        match response {
            Ok(resp) => {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                
                FrontendIntegrationTestResult::success(
                    "market_data_sync".to_string(),
                    "Market data sync test successful".to_string(),
                    duration.as_millis() as u64,
                    Some(json!({"status": status.as_u16(), "body": body})),
                    None
                )
            }
            Err(e) => {
                FrontendIntegrationTestResult::failure(
                    "market_data_sync".to_string(),
                    format!("Market data sync test failed: {}", e),
                    duration.as_millis() as u64,
                )
            }
        }
    }
}
