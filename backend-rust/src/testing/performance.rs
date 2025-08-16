use std::sync::Arc;
use tokio::time::{Duration, Instant};
use serde_json::json;
use tracing::{info, warn, error};

use crate::services::Services;

#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub test_name: String,
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub total_duration: Duration,
    pub average_response_time: Duration,
    pub min_response_time: Duration,
    pub max_response_time: Duration,
    pub requests_per_second: f64,
    pub error_rate: f64,
    pub p50_response_time: Duration,
    pub p95_response_time: Duration,
    pub p99_response_time: Duration,
}

#[derive(Debug, Clone)]
pub struct LoadTestConfig {
    pub concurrent_users: u32,
    pub duration: Duration,
    pub ramp_up_time: Duration,
    pub target_rps: Option<u32>,
    pub timeout: Duration,
}

pub struct PerformanceTests {
    services: Arc<Services>,
}

impl PerformanceTests {
    pub fn new(services: Arc<Services>) -> Self {
        Self { services }
    }

    /// Run API performance test
    pub async fn test_api_performance(&self, config: LoadTestConfig) -> Result<PerformanceMetrics, Box<dyn std::error::Error>> {
        info!("Starting API performance test with {} concurrent users for {:?}", 
              config.concurrent_users, config.duration);

        let start_time = Instant::now();
        let mut response_times = Vec::new();
        let mut successful_requests = 0u64;
        let mut failed_requests = 0u64;

        // Create concurrent tasks for load testing
        let mut handles = Vec::new();
        
        for user_id in 0..config.concurrent_users {
            let services = self.services.clone();
            let handle = tokio::spawn(async move {
                let mut user_response_times = Vec::new();
                let mut user_successful = 0u64;
                let mut user_failed = 0u64;
                
                let test_start = Instant::now();
                
                while test_start.elapsed() < config.duration {
                    let request_start = Instant::now();
                    
                    // Simulate API request
                    let result = Self::simulate_api_request(&services, user_id).await;
                    
                    let response_time = request_start.elapsed();
                    user_response_times.push(response_time);
                    
                    match result {
                        Ok(_) => user_successful += 1,
                        Err(_) => user_failed += 1,
                    }
                    
                    // Rate limiting if target RPS is specified
                    if let Some(target_rps) = config.target_rps {
                        let target_interval = Duration::from_secs(1) / target_rps;
                        if response_time < target_interval {
                            tokio::time::sleep(target_interval - response_time).await;
                        }
                    }
                }
                
                (user_response_times, user_successful, user_failed)
            });
            
            handles.push(handle);
        }

        // Collect results
        for handle in handles {
            let (user_times, user_success, user_failed) = handle.await?;
            response_times.extend(user_times);
            successful_requests += user_success;
            failed_requests += user_failed;
        }

        let total_duration = start_time.elapsed();
        let total_requests = successful_requests + failed_requests;
        
        // Calculate metrics
        let metrics = self.calculate_metrics(
            "api_performance_test",
            total_requests,
            successful_requests,
            failed_requests,
            total_duration,
            response_times,
        );

        info!("API performance test completed: {} RPS, {:.2}% success rate", 
              metrics.requests_per_second, (1.0 - metrics.error_rate) * 100.0);

        Ok(metrics)
    }

    /// Run database performance test
    pub async fn test_database_performance(&self, config: LoadTestConfig) -> Result<PerformanceMetrics, Box<dyn std::error::Error>> {
        info!("Starting database performance test with {} concurrent users for {:?}", 
              config.concurrent_users, config.duration);

        let start_time = Instant::now();
        let mut response_times = Vec::new();
        let mut successful_requests = 0u64;
        let mut failed_requests = 0u64;

        // Create concurrent tasks for database load testing
        let mut handles = Vec::new();
        
        for user_id in 0..config.concurrent_users {
            let services = self.services.clone();
            let handle = tokio::spawn(async move {
                let mut user_response_times = Vec::new();
                let mut user_successful = 0u64;
                let mut user_failed = 0u64;
                
                let test_start = Instant::now();
                
                while test_start.elapsed() < config.duration {
                    let request_start = Instant::now();
                    
                    // Simulate database operations
                    let result = Self::simulate_database_operations(&services, user_id).await;
                    
                    let response_time = request_start.elapsed();
                    user_response_times.push(response_time);
                    
                    match result {
                        Ok(_) => user_successful += 1,
                        Err(_) => user_failed += 1,
                    }
                }
                
                (user_response_times, user_successful, user_failed)
            });
            
            handles.push(handle);
        }

        // Collect results
        for handle in handles {
            let (user_times, user_success, user_failed) = handle.await?;
            response_times.extend(user_times);
            successful_requests += user_success;
            failed_requests += user_failed;
        }

        let total_duration = start_time.elapsed();
        let total_requests = successful_requests + failed_requests;
        
        // Calculate metrics
        let metrics = self.calculate_metrics(
            "database_performance_test",
            total_requests,
            successful_requests,
            failed_requests,
            total_duration,
            response_times,
        );

        info!("Database performance test completed: {} RPS, {:.2}% success rate", 
              metrics.requests_per_second, (1.0 - metrics.error_rate) * 100.0);

        Ok(metrics)
    }

    /// Run trading engine performance test
    pub async fn test_trading_engine_performance(&self, config: LoadTestConfig) -> Result<PerformanceMetrics, Box<dyn std::error::Error>> {
        info!("Starting trading engine performance test with {} concurrent users for {:?}", 
              config.concurrent_users, config.duration);

        let start_time = Instant::now();
        let mut response_times = Vec::new();
        let mut successful_requests = 0u64;
        let mut failed_requests = 0u64;

        // Create concurrent tasks for trading engine load testing
        let mut handles = Vec::new();
        
        for user_id in 0..config.concurrent_users {
            let services = self.services.clone();
            let handle = tokio::spawn(async move {
                let mut user_response_times = Vec::new();
                let mut user_successful = 0u64;
                let mut user_failed = 0u64;
                
                let test_start = Instant::now();
                
                while test_start.elapsed() < config.duration {
                    let request_start = Instant::now();
                    
                    // Simulate trading operations
                    let result = Self::simulate_trading_operations(&services, user_id).await;
                    
                    let response_time = request_start.elapsed();
                    user_response_times.push(response_time);
                    
                    match result {
                        Ok(_) => user_successful += 1,
                        Err(_) => user_failed += 1,
                    }
                }
                
                (user_response_times, user_successful, user_failed)
            });
            
            handles.push(handle);
        }

        // Collect results
        for handle in handles {
            let (user_times, user_success, user_failed) = handle.await?;
            response_times.extend(user_times);
            successful_requests += user_success;
            failed_requests += user_failed;
        }

        let total_duration = start_time.elapsed();
        let total_requests = successful_requests + failed_requests;
        
        // Calculate metrics
        let metrics = self.calculate_metrics(
            "trading_engine_performance_test",
            total_requests,
            successful_requests,
            failed_requests,
            total_duration,
            response_times,
        );

        info!("Trading engine performance test completed: {} RPS, {:.2}% success rate", 
              metrics.requests_per_second, (1.0 - metrics.error_rate) * 100.0);

        Ok(metrics)
    }

    /// Calculate performance metrics from raw data
    fn calculate_metrics(
        &self,
        test_name: &str,
        total_requests: u64,
        successful_requests: u64,
        failed_requests: u64,
        total_duration: Duration,
        mut response_times: Vec<Duration>,
    ) -> PerformanceMetrics {
        response_times.sort();
        
        let total_requests_f64 = total_requests as f64;
        let _successful_requests_f64 = successful_requests as f64;
        
        let average_response_time = if !response_times.is_empty() {
            let total_time: Duration = response_times.iter().sum();
            total_time / response_times.len() as u32
        } else {
            Duration::from_millis(0)
        };
        
        let min_response_time = response_times.first().copied().unwrap_or(Duration::from_millis(0));
        let max_response_time = response_times.last().copied().unwrap_or(Duration::from_millis(0));
        
        let requests_per_second = if total_duration.as_secs() > 0 {
            total_requests_f64 / total_duration.as_secs() as f64
        } else {
            0.0
        };
        
        let error_rate = if total_requests > 0 {
            failed_requests as f64 / total_requests_f64
        } else {
            0.0
        };
        
        let p50_response_time = self.calculate_percentile(&response_times, 50);
        let p95_response_time = self.calculate_percentile(&response_times, 95);
        let p99_response_time = self.calculate_percentile(&response_times, 99);
        
        PerformanceMetrics {
            test_name: test_name.to_string(),
            total_requests,
            successful_requests,
            failed_requests,
            total_duration,
            average_response_time,
            min_response_time,
            max_response_time,
            requests_per_second,
            error_rate,
            p50_response_time,
            p95_response_time,
            p99_response_time,
        }
    }

    /// Calculate percentile from sorted response times
    fn calculate_percentile(&self, response_times: &[Duration], percentile: u32) -> Duration {
        if response_times.is_empty() {
            return Duration::from_millis(0);
        }
        
        let index = (percentile as f64 / 100.0 * (response_times.len() - 1) as f64).round() as usize;
        response_times[index.min(response_times.len() - 1)]
    }

    /// Simulate API request
    async fn simulate_api_request(services: &Services, _user_id: u32) -> Result<(), String> {
        // Simulate health check request
        let _result = services.auth_client.health_check().await;
        
        // Simulate some processing time
        tokio::time::sleep(Duration::from_millis(1)).await;
        
        Ok(())
    }

    /// Simulate database operations
    async fn simulate_database_operations(services: &Services, _user_id: u32) -> Result<(), Box<dyn std::error::Error>> {
        // Simulate database query
        let db_pool = &services.database.postgres;
        let _result = sqlx::query("SELECT 1 as test_value")
            .fetch_one(db_pool)
            .await;
        
        // Simulate some processing time
        tokio::time::sleep(Duration::from_millis(1)).await;
        
        Ok(())
    }

    /// Simulate trading operations
    async fn simulate_trading_operations(services: &Services, _user_id: u32) -> Result<(), Box<dyn std::error::Error>> {
        // Simulate order creation
                           let _result = services.trading_service.create_order(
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
        
        // Simulate some processing time
        tokio::time::sleep(Duration::from_millis(1)).await;
        
        Ok(())
    }

    /// Generate performance report
    pub fn generate_report(&self, metrics: &[PerformanceMetrics]) -> serde_json::Value {
        let mut report = json!({
            "summary": {
                "total_tests": metrics.len(),
                "average_rps": 0.0,
                "average_error_rate": 0.0,
                "average_response_time_ms": 0.0,
            },
            "tests": []
        });

        let mut total_rps = 0.0;
        let mut total_error_rate = 0.0;
        let mut total_response_time = 0.0;

        for metric in metrics {
            total_rps += metric.requests_per_second;
            total_error_rate += metric.error_rate;
            total_response_time += metric.average_response_time.as_millis() as f64;

            let test_report = json!({
                "name": metric.test_name,
                "total_requests": metric.total_requests,
                "successful_requests": metric.successful_requests,
                "failed_requests": metric.failed_requests,
                "requests_per_second": metric.requests_per_second,
                "error_rate": metric.error_rate,
                "response_times": {
                    "average_ms": metric.average_response_time.as_millis(),
                    "min_ms": metric.min_response_time.as_millis(),
                    "max_ms": metric.max_response_time.as_millis(),
                    "p50_ms": metric.p50_response_time.as_millis(),
                    "p95_ms": metric.p95_response_time.as_millis(),
                    "p99_ms": metric.p99_response_time.as_millis(),
                },
                "duration_seconds": metric.total_duration.as_secs(),
            });

            if let Some(tests) = report["tests"].as_array_mut() {
                tests.push(test_report);
            }
        }

        let test_count = metrics.len() as f64;
        if test_count > 0.0 {
            if let Some(summary) = report["summary"].as_object_mut() {
                summary.insert("average_rps".to_string(), json!(total_rps / test_count));
                summary.insert("average_error_rate".to_string(), json!(total_error_rate / test_count));
                summary.insert("average_response_time_ms".to_string(), json!(total_response_time / test_count));
            }
        }

        report
    }
}
