use std::sync::Arc;
use tokio::time::{Duration, Instant};
use serde_json::json;
use tracing::{info, warn, error};

use crate::config::Config;
use crate::services::Services;
use crate::auth_client::AuthClient;
use crate::database::Database;

#[derive(Debug, Clone)]
pub struct TestResult {
    pub test_name: String,
    pub success: bool,
    pub duration: Duration,
    pub error_message: Option<String>,
    pub details: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct IntegrationTestSuite {
    pub name: String,
    pub tests: Vec<IntegrationTestType>,
}

#[derive(Debug, Clone)]
pub enum IntegrationTestType {
    AuthService(AuthServiceIntegrationTest),
    Database(DatabaseIntegrationTest),
    RiskManagement(RiskManagementIntegrationTest),
    Compliance(ComplianceIntegrationTest),
    Api(ApiIntegrationTest),
}

impl IntegrationTestType {
    fn name(&self) -> &str {
        match self {
            IntegrationTestType::AuthService(_) => "auth_service_integration",
            IntegrationTestType::Database(_) => "database_integration",
            IntegrationTestType::RiskManagement(_) => "risk_management_integration",
            IntegrationTestType::Compliance(_) => "compliance_integration",
            IntegrationTestType::Api(_) => "api_integration",
        }
    }

    fn description(&self) -> &str {
        match self {
            IntegrationTestType::AuthService(_) => "Test integration with auth service",
            IntegrationTestType::Database(_) => "Test database connectivity and operations",
            IntegrationTestType::RiskManagement(_) => "Test risk management system integration",
            IntegrationTestType::Compliance(_) => "Test compliance system integration",
            IntegrationTestType::Api(_) => "Test API endpoints and functionality",
        }
    }

    async fn run(&self, services: &Services) -> Result<TestResult, Box<dyn std::error::Error>> {
        match self {
            IntegrationTestType::AuthService(test) => test.run(services).await,
            IntegrationTestType::Database(test) => test.run(services).await,
            IntegrationTestType::RiskManagement(test) => test.run(services).await,
            IntegrationTestType::Compliance(test) => test.run(services).await,
            IntegrationTestType::Api(test) => test.run(services).await,
        }
    }
}

pub trait IntegrationTest: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    async fn run(&self, services: &Services) -> Result<TestResult, Box<dyn std::error::Error>>;
}

pub struct IntegrationTests {
    services: Arc<Services>,
    test_suites: Vec<IntegrationTestSuite>,
}

impl IntegrationTests {
    pub fn new(services: Arc<Services>) -> Self {
        Self {
            services,
            test_suites: Vec::new(),
        }
    }

    /// Add a test suite
    pub fn add_suite(&mut self, suite: IntegrationTestSuite) {
        self.test_suites.push(suite);
    }

    /// Run all integration tests
    pub async fn run_all(&self) -> Result<Vec<TestResult>, Box<dyn std::error::Error>> {
        let mut results = Vec::new();
        
        for suite in &self.test_suites {
            info!("Running test suite: {}", suite.name);
            
            for test in &suite.tests {
                let start = Instant::now();
                let result = match test.run(&self.services).await {
                    Ok(mut result) => {
                        result.duration = start.elapsed();
                        result
                    }
                    Err(e) => TestResult {
                        test_name: test.name().to_string(),
                        success: false,
                        duration: start.elapsed(),
                        error_message: Some(e.to_string()),
                        details: json!({}),
                    }
                };
                
                results.push(result.clone());
                
                if result.success {
                    info!("✅ Test passed: {} ({:?})", result.test_name, result.duration);
                } else {
                    error!("❌ Test failed: {} ({:?}) - {}", 
                           result.test_name, result.duration, 
                           result.error_message.as_deref().unwrap_or("Unknown error"));
                }
            }
        }
        
        Ok(results)
    }

    /// Run specific test suite
    pub async fn run_suite(&self, suite_name: &str) -> Result<Vec<TestResult>, Box<dyn std::error::Error>> {
        let suite = self.test_suites.iter()
            .find(|s| s.name == suite_name)
            .ok_or_else(|| format!("Test suite '{}' not found", suite_name))?;
        
        let mut results = Vec::new();
        info!("Running test suite: {}", suite.name);
        
        for test in &suite.tests {
            let start = Instant::now();
            let result = match test.run(&self.services).await {
                Ok(mut result) => {
                    result.duration = start.elapsed();
                    result
                }
                Err(e) => TestResult {
                    test_name: test.name().to_string(),
                    success: false,
                    duration: start.elapsed(),
                    error_message: Some(e.to_string()),
                    details: json!({}),
                }
            };
            
            results.push(result);
        }
        
        Ok(results)
    }

    /// Generate test report
    pub fn generate_report(&self, results: &[TestResult]) -> serde_json::Value {
        let total_tests = results.len();
        let passed_tests = results.iter().filter(|r| r.success).count();
        let failed_tests = total_tests - passed_tests;
        let total_duration: Duration = results.iter().map(|r| r.duration).sum();
        
        let test_details: Vec<serde_json::Value> = results.iter().map(|r| {
            json!({
                "name": r.test_name,
                "success": r.success,
                "duration_ms": r.duration.as_millis(),
                "error": r.error_message,
                "details": r.details
            })
        }).collect();
        
        json!({
            "summary": {
                "total_tests": total_tests,
                "passed_tests": passed_tests,
                "failed_tests": failed_tests,
                "success_rate": if total_tests > 0 { (passed_tests as f64 / total_tests as f64) * 100.0 } else { 0.0 },
                "total_duration_ms": total_duration.as_millis(),
                "average_duration_ms": if total_tests > 0 { total_duration.as_millis() / total_tests as u128 } else { 0 }
            },
            "tests": test_details
        })
    }
}

// Auth Service Integration Tests
#[derive(Debug, Clone)]
pub struct AuthServiceIntegrationTest;

impl IntegrationTest for AuthServiceIntegrationTest {
    fn name(&self) -> &str {
        "auth_service_integration"
    }
    
    fn description(&self) -> &str {
        "Test integration with auth service"
    }
    
    async fn run(&self, services: &Services) -> Result<TestResult, Box<dyn std::error::Error>> {
        // Test auth service health check
        let health_result = services.auth_client.health_check().await;
        
        let success = health_result.is_ok();
        let error_message = health_result.err().map(|e| e.to_string());
        
        Ok(TestResult {
            test_name: self.name().to_string(),
            success,
            duration: Duration::from_millis(0), // Will be set by caller
            error_message,
            details: json!({
                "health_check": success,
                "auth_service_url": "configured_url"
            }),
        })
    }
}

// Database Integration Tests
#[derive(Debug, Clone)]
pub struct DatabaseIntegrationTest;

impl IntegrationTest for DatabaseIntegrationTest {
    fn name(&self) -> &str {
        "database_integration"
    }
    
    fn description(&self) -> &str {
        "Test database connectivity and operations"
    }
    
    async fn run(&self, services: &Services) -> Result<TestResult, Box<dyn std::error::Error>> {
        // Test database connectivity
        let db_pool = &services.database.postgres;
        
        // Simple query test
        let result = sqlx::query("SELECT 1 as test_value")
            .fetch_one(db_pool)
            .await;
        
        let success = result.is_ok();
        let error_message = result.err().map(|e| e.to_string());
        
        Ok(TestResult {
            test_name: self.name().to_string(),
            success,
            duration: Duration::from_millis(0), // Will be set by caller
            error_message,
            details: json!({
                "database_connection": success,
                "query_test": success
            }),
        })
    }
}

// Risk Management Integration Tests
#[derive(Debug, Clone)]
pub struct RiskManagementIntegrationTest;

impl IntegrationTest for RiskManagementIntegrationTest {
    fn name(&self) -> &str {
        "risk_management_integration"
    }
    
    fn description(&self) -> &str {
        "Test risk management system integration"
    }
    
    async fn run(&self, services: &Services) -> Result<TestResult, Box<dyn std::error::Error>> {
        // Test position monitoring
        let position_result = services.position_monitor.get_user_positions(uuid::Uuid::new_v4()).await;
        
        // Test margin management
        let margin_result = services.margin_manager.get_all_active_margin_calls().await;
        
        // Test risk limits
        let limits_result = services.risk_limits.get_user_limits(uuid::Uuid::new_v4()).await;
        
        let success = position_result.is_ok() && margin_result.is_ok() && limits_result.is_ok();
        let error_message = if !success {
            Some("One or more risk management components failed".to_string())
        } else {
            None
        };
        
        Ok(TestResult {
            test_name: self.name().to_string(),
            success,
            duration: Duration::from_millis(0), // Will be set by caller
            error_message,
            details: json!({
                "position_monitoring": position_result.is_ok(),
                "margin_management": margin_result.is_ok(),
                "risk_limits": limits_result.is_ok()
            }),
        })
    }
}

// Compliance Integration Tests
#[derive(Debug, Clone)]
pub struct ComplianceIntegrationTest;

impl IntegrationTest for ComplianceIntegrationTest {
    fn name(&self) -> &str {
        "compliance_integration"
    }
    
    fn description(&self) -> &str {
        "Test compliance system integration"
    }
    
    async fn run(&self, services: &Services) -> Result<TestResult, Box<dyn std::error::Error>> {
        // Test regulatory reporting
        let reporting_result = services.regulatory_reporting.get_report_configs().await;
        
        // Test audit trail
        let audit_result = services.audit_trail.get_summary(
            chrono::Utc::now() - chrono::Duration::hours(1),
            chrono::Utc::now()
        ).await;
        
        let success = reporting_result.is_ok() && audit_result.is_ok();
        let error_message = if !success {
            Some("One or more compliance components failed".to_string())
        } else {
            None
        };
        
        Ok(TestResult {
            test_name: self.name().to_string(),
            success,
            duration: Duration::from_millis(0), // Will be set by caller
            error_message,
            details: json!({
                "regulatory_reporting": reporting_result.is_ok(),
                "audit_trail": audit_result.is_ok()
            }),
        })
    }
}

// API Integration Tests
#[derive(Debug, Clone)]
pub struct ApiIntegrationTest;

impl IntegrationTest for ApiIntegrationTest {
    fn name(&self) -> &str {
        "api_integration"
    }
    
    fn description(&self) -> &str {
        "Test API endpoints and functionality"
    }
    
    async fn run(&self, services: &Services) -> Result<TestResult, Box<dyn std::error::Error>> {
        // Test trading service
        let trading_result = services.trading_service.create_order(
            crate::models::Order {
                base: crate::models::BaseModel {
                    id: uuid::Uuid::new_v4(),
                    created_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                },
                user_id: uuid::Uuid::new_v4(),
                market_id: "BTC-USD".to_string(),
                side: crate::models::OrderSide::Buy,
                order_type: crate::models::OrderType::Limit,
                quantity: rust_decimal::Decimal::new(100, 0),
                price: Some(rust_decimal::Decimal::new(50000, 0)),
                filled_quantity: rust_decimal::Decimal::ZERO,
                remaining_quantity: rust_decimal::Decimal::new(100, 0),
                state: crate::models::OrderState::Pending,
                stop_price: None,
                time_in_force: crate::models::TimeInForce::GoodTillCancel,
                post_only: false,
                reduce_only: false,
                iceberg: false,
                iceberg_visible_quantity: None,
                client_order_id: None,
                source: crate::models::OrderSource::Api,
                sequence: 0,
                maker_fee_rate: rust_decimal::Decimal::ZERO,
                taker_fee_rate: rust_decimal::Decimal::ZERO,
                total_fee: rust_decimal::Decimal::ZERO,
                fee_currency: "USD".to_string(),
                locked_amount: rust_decimal::Decimal::ZERO,
                locked_currency: "USD".to_string(),
                executed_at: None,
                cancelled_at: None,
                cancelled_reason: None,
                cancelled_by: None,
                updated_by: None,
                version: 1,
            }
        ).await;
        
        let success = trading_result.is_ok();
        let error_message = trading_result.err().map(|e| e.to_string());
        
        Ok(TestResult {
            test_name: self.name().to_string(),
            success,
            duration: Duration::from_millis(0), // Will be set by caller
            error_message,
            details: json!({
                "trading_service": success,
                "order_creation": success
            }),
        })
    }
}
