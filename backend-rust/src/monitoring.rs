use std::sync::Arc;
use std::time::{Duration, Instant};
use metrics::{counter, gauge, histogram};
use metrics_exporter_prometheus::PrometheusBuilder;
use tokio::sync::RwLock;
use tracing::{info, error};
use rust_decimal::prelude::*;

pub struct Metrics {
    prometheus_builder: PrometheusBuilder,
    start_time: Instant,
    order_processing_times: Arc<RwLock<Vec<Duration>>>,
}

impl Metrics {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let prometheus_builder = PrometheusBuilder::new();
        
        Ok(Self {
            prometheus_builder,
            start_time: Instant::now(),
            order_processing_times: Arc::new(RwLock::new(Vec::new())),
        })
    }

    pub fn setup_prometheus(&mut self, port: u16) -> Result<(), Box<dyn std::error::Error>> {
        let prometheus_handle = std::mem::replace(&mut self.prometheus_builder, PrometheusBuilder::new())
            .install_recorder()?;

        // Start Prometheus HTTP server
        let addr = format!("0.0.0.0:{}", port);
        tokio::spawn(async move {
            let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
            info!("Prometheus metrics server listening on {}", addr);
            
            loop {
                let (_stream, _) = listener.accept().await.unwrap();
                let prometheus_handle = prometheus_handle.clone();
                
                tokio::spawn(async move {
                    let response = prometheus_handle.render();
                    let (mut write, _read) = tokio::io::duplex(1024);
                    let _ = tokio::io::AsyncWriteExt::write_all(&mut write, response.as_bytes()).await;
                });
            }
        });

        Ok(())
    }

    // Order metrics
    pub fn increment_orders_created(&self) {
        counter!("orbitex_orders_created_total", 1);
    }

    pub fn increment_orders_cancelled(&self) {
        counter!("orbitex_orders_cancelled_total", 1);
    }

    pub fn increment_orders_filled(&self) {
        counter!("orbitex_orders_filled_total", 1);
    }

    pub fn increment_orders_rejected(&self) {
        counter!("orbitex_orders_rejected_total", 1);
    }

    pub fn increment_orders_processed(&self) {
        counter!("orbitex_orders_processed_total", 1);
    }

    pub fn increment_order_errors(&self) {
        counter!("orbitex_order_errors_total", 1);
    }

    pub fn record_order_processing_time(&self, duration: Duration) {
        histogram!("orbitex_order_processing_duration_seconds", duration.as_secs_f64());
        
        // Store for percentile calculations
        let times = self.order_processing_times.clone();
        tokio::spawn(async move {
            times.write().await.push(duration);
            
            // Keep only last 1000 measurements
            if times.read().await.len() > 1000 {
                times.write().await.remove(0);
            }
        });
    }

    // Trade metrics
    pub fn increment_trades_executed(&self) {
        counter!("orbitex_trades_executed_total", 1);
    }

    pub fn record_trade(&self, price: rust_decimal::Decimal, quantity: rust_decimal::Decimal) {
        counter!("orbitex_trades_volume_total", quantity.to_u64().unwrap_or(0));
        gauge!("orbitex_last_trade_price", price.to_f64().unwrap_or(0.0));
    }

    // Market data metrics
    pub fn increment_market_data_updates(&self) {
        counter!("orbitex_market_data_updates_total", 1);
    }

    pub fn record_market_data_latency(&self, latency: Duration) {
        histogram!("orbitex_market_data_latency_seconds", latency.as_secs_f64());
    }

    // User metrics
    pub fn increment_users_registered(&self) {
        counter!("orbitex_users_registered_total", 1);
    }

    pub fn increment_users_logged_in(&self) {
        counter!("orbitex_users_logged_in_total", 1);
    }

    pub fn set_active_users(&self, count: u64) {
        gauge!("orbitex_active_users", count as f64);
    }

    // API metrics
    pub fn increment_api_requests(&self, endpoint: &str, method: &str) {
        counter!("orbitex_api_requests_total", 1, "endpoint" => endpoint.to_string(), "method" => method.to_string());
    }

    pub fn increment_api_errors(&self, endpoint: &str, status_code: u16) {
        counter!("orbitex_api_errors_total", 1, "endpoint" => endpoint.to_string(), "status_code" => status_code.to_string());
    }

    pub fn record_api_response_time(&self, endpoint: &str, duration: Duration) {
        histogram!("orbitex_api_response_time_seconds", duration.as_secs_f64(), "endpoint" => endpoint.to_string());
    }

    // Database metrics
    pub fn increment_database_queries(&self) {
        counter!("orbitex_database_queries_total", 1);
    }

    pub fn increment_database_errors(&self) {
        counter!("orbitex_database_errors_total", 1);
    }

    pub fn record_database_query_time(&self, duration: Duration) {
        histogram!("orbitex_database_query_duration_seconds", duration.as_secs_f64());
    }

    // Blockchain metrics
    pub fn increment_deposits_processed(&self) {
        counter!("orbitex_deposits_processed_total", 1);
    }

    pub fn increment_withdrawals_processed(&self) {
        counter!("orbitex_withdrawals_processed_total", 1);
    }

    pub fn increment_blockchain_syncs(&self, blockchain: &str) {
        counter!("orbitex_blockchain_syncs_total", 1, "blockchain" => blockchain.to_string());
    }

    // Notification metrics
    pub fn increment_notifications_sent(&self) {
        counter!("orbitex_notifications_sent_total", 1);
    }

    pub fn increment_notification_errors(&self) {
        counter!("orbitex_notification_errors_total", 1);
    }

    pub fn increment_order_notifications(&self) {
        counter!("orbitex_order_notifications_total", 1);
    }

    pub fn increment_trade_notifications(&self) {
        counter!("orbitex_trade_notifications_total", 1);
    }

    pub fn increment_deposit_notifications(&self) {
        counter!("orbitex_deposit_notifications_total", 1);
    }

    pub fn increment_withdrawal_notifications(&self) {
        counter!("orbitex_withdrawal_notifications_total", 1);
    }

    pub fn increment_security_alerts(&self) {
        counter!("orbitex_security_alerts_total", 1);
    }

    pub fn increment_system_notifications(&self) {
        counter!("orbitex_system_notifications_total", 1);
    }

    pub fn record_notification_processing_time(&self, duration: Duration) {
        histogram!("orbitex_notification_processing_time_seconds", duration.as_secs_f64());
    }

    pub fn increment_addresses_generated(&self) {
        counter!("orbitex_addresses_generated_total", 1);
    }

    pub fn record_blockchain_operation_time(&self, duration: Duration) {
        histogram!("orbitex_blockchain_operation_time_seconds", duration.as_secs_f64());
    }

    // System metrics
    pub fn record_memory_usage(&self, bytes: u64) {
        gauge!("orbitex_memory_usage_bytes", bytes as f64);
    }

    pub fn record_cpu_usage(&self, percentage: f64) {
        gauge!("orbitex_cpu_usage_percentage", percentage);
    }

    pub fn record_disk_usage(&self, bytes: u64) {
        gauge!("orbitex_disk_usage_bytes", bytes as f64);
    }

    // Order book metrics
    pub fn set_order_book_depth(&self, market: &str, bids: u64, asks: u64) {
        gauge!("orbitex_order_book_depth", bids as f64, "market" => market.to_string(), "side" => "bids".to_string());
        gauge!("orbitex_order_book_depth", asks as f64, "market" => market.to_string(), "side" => "asks".to_string());
    }

    pub fn record_order_book_spread(&self, market: &str, spread: rust_decimal::Decimal) {
        gauge!("orbitex_order_book_spread", spread.to_f64().unwrap_or(0.0), "market" => market.to_string());
    }

    // Performance metrics
    pub fn get_uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    pub async fn get_order_processing_percentiles(&self) -> (f64, f64, f64) {
        let times = self.order_processing_times.read().await;
        if times.is_empty() {
            return (0.0, 0.0, 0.0);
        }

        let mut sorted_times: Vec<Duration> = times.clone();
        sorted_times.sort();

        let p50_idx = (sorted_times.len() as f64 * 0.5) as usize;
        let p95_idx = (sorted_times.len() as f64 * 0.95) as usize;
        let p99_idx = (sorted_times.len() as f64 * 0.99) as usize;

        let p50 = sorted_times.get(p50_idx).unwrap_or(&Duration::ZERO).as_micros() as f64;
        let p95 = sorted_times.get(p95_idx).unwrap_or(&Duration::ZERO).as_micros() as f64;
        let p99 = sorted_times.get(p99_idx).unwrap_or(&Duration::ZERO).as_micros() as f64;

        (p50, p95, p99)
    }

    // Health check
    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Basic health check - can be extended with more checks
        let uptime = self.get_uptime();
        if uptime < Duration::from_secs(1) {
            return Err("Service just started".into());
        }
        Ok(())
    }
}
