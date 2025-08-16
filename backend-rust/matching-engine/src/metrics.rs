use metrics::{counter, gauge, histogram};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{error, info};

pub struct Metrics {
    start_time: Instant,
    order_processing_times: Arc<RwLock<Vec<Duration>>>,
    trade_execution_times: Arc<RwLock<Vec<Duration>>>,
    orderbook_update_times: Arc<RwLock<Vec<Duration>>>,
}

impl Metrics {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            start_time: Instant::now(),
            order_processing_times: Arc::new(RwLock::new(Vec::new())),
            trade_execution_times: Arc::new(RwLock::new(Vec::new())),
            orderbook_update_times: Arc::new(RwLock::new(Vec::new())),
        })
    }

    // Order metrics
    pub fn increment_orders_received(&self) {
        counter!("matching_engine_orders_received_total", 1);
    }

    pub fn increment_orders_processed(&self) {
        counter!("matching_engine_orders_processed_total", 1);
    }

    pub fn increment_orders_matched(&self) {
        counter!("matching_engine_orders_matched_total", 1);
    }

    pub fn increment_orders_rejected(&self) {
        counter!("matching_engine_orders_rejected_total", 1);
    }

    pub fn increment_orders_cancelled(&self) {
        counter!("matching_engine_orders_cancelled_total", 1);
    }

    pub fn record_order_processing_time(&self, duration: Duration) {
        histogram!(
            "matching_engine_order_processing_duration_seconds",
            duration.as_secs_f64()
        );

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
        counter!("matching_engine_trades_executed_total", 1);
    }

    pub fn record_trade_execution_time(&self, duration: Duration) {
        histogram!(
            "matching_engine_trade_execution_duration_seconds",
            duration.as_secs_f64()
        );

        let times = self.trade_execution_times.clone();
        tokio::spawn(async move {
            times.write().await.push(duration);

            if times.read().await.len() > 1000 {
                times.write().await.remove(0);
            }
        });
    }

    pub fn record_trade(&self, price: rust_decimal::Decimal, quantity: rust_decimal::Decimal) {
        counter!(
            "matching_engine_trades_volume_total",
            quantity.to_f64().unwrap_or(0.0)
        );
        gauge!(
            "matching_engine_last_trade_price",
            price.to_f64().unwrap_or(0.0)
        );
    }

    // Order book metrics
    pub fn increment_orderbook_updates(&self) {
        counter!("matching_engine_orderbook_updates_total", 1);
    }

    pub fn record_orderbook_update_time(&self, duration: Duration) {
        histogram!(
            "matching_engine_orderbook_update_duration_seconds",
            duration.as_secs_f64()
        );

        let times = self.orderbook_update_times.clone();
        tokio::spawn(async move {
            times.write().await.push(duration);

            if times.read().await.len() > 1000 {
                times.write().await.remove(0);
            }
        });
    }

    pub fn set_orderbook_depth(&self, bids: u64, asks: u64) {
        gauge!("matching_engine_orderbook_depth", bids as f64, "side" => "bids".to_string());
        gauge!("matching_engine_orderbook_depth", asks as f64, "side" => "asks".to_string());
    }

    pub fn record_orderbook_spread(&self, spread: rust_decimal::Decimal) {
        gauge!(
            "matching_engine_orderbook_spread",
            spread.to_f64().unwrap_or(0.0)
        );
    }

    // Market data metrics
    pub fn increment_market_data_updates(&self) {
        counter!("matching_engine_market_data_updates_total", 1);
    }

    pub fn record_market_data_latency(&self, latency: Duration) {
        histogram!(
            "matching_engine_market_data_latency_seconds",
            latency.as_secs_f64()
        );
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

        let p50 = sorted_times
            .get(p50_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;
        let p95 = sorted_times
            .get(p95_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;
        let p99 = sorted_times
            .get(p99_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;

        (p50, p95, p99)
    }

    pub async fn get_trade_execution_percentiles(&self) -> (f64, f64, f64) {
        let times = self.trade_execution_times.read().await;
        if times.is_empty() {
            return (0.0, 0.0, 0.0);
        }

        let mut sorted_times: Vec<Duration> = times.clone();
        sorted_times.sort();

        let p50_idx = (sorted_times.len() as f64 * 0.5) as usize;
        let p95_idx = (sorted_times.len() as f64 * 0.95) as usize;
        let p99_idx = (sorted_times.len() as f64 * 0.99) as usize;

        let p50 = sorted_times
            .get(p50_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;
        let p95 = sorted_times
            .get(p95_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;
        let p99 = sorted_times
            .get(p99_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;

        (p50, p95, p99)
    }

    pub async fn get_orderbook_update_percentiles(&self) -> (f64, f64, f64) {
        let times = self.orderbook_update_times.read().await;
        if times.is_empty() {
            return (0.0, 0.0, 0.0);
        }

        let mut sorted_times: Vec<Duration> = times.clone();
        sorted_times.sort();

        let p50_idx = (sorted_times.len() as f64 * 0.5) as usize;
        let p95_idx = (sorted_times.len() as f64 * 0.95) as usize;
        let p99_idx = (sorted_times.len() as f64 * 0.99) as usize;

        let p50 = sorted_times
            .get(p50_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;
        let p95 = sorted_times
            .get(p95_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;
        let p99 = sorted_times
            .get(p99_idx)
            .unwrap_or(&Duration::ZERO)
            .as_micros() as f64;

        (p50, p95, p99)
    }

    // Health check
    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        let uptime = self.get_uptime();
        if uptime < Duration::from_secs(1) {
            return Err("Service just started".into());
        }
        Ok(())
    }
}
