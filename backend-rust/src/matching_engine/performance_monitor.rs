//! Performance Monitor for High-Frequency Trading
//! 
//! This module implements real-time performance monitoring for the matching engine,
//! including latency tracking, throughput metrics, and system resource monitoring.

use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

use super::order_book::Trade;

/// Performance Metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub timestamp: DateTime<Utc>,
    pub orders_per_second: f64,
    pub trades_per_second: f64,
    pub average_latency_ns: u64,
    pub p50_latency_ns: u64,
    pub p95_latency_ns: u64,
    pub p99_latency_ns: u64,
    pub max_latency_ns: u64,
    pub memory_usage_mb: f64,
    pub cpu_usage_percent: f64,
    pub queue_depth: usize,
}

/// Performance Monitor
pub struct PerformanceMonitor {
    latencies: Arc<RwLock<VecDeque<u64>>>,
    order_timestamps: Arc<RwLock<VecDeque<DateTime<Utc>>>>,
    trade_timestamps: Arc<RwLock<VecDeque<DateTime<Utc>>>>,
    running: Arc<RwLock<bool>>,
    max_samples: usize,
}

impl PerformanceMonitor {
    /// Create a new performance monitor
    pub fn new() -> Self {
        Self {
            latencies: Arc::new(RwLock::new(VecDeque::new())),
            order_timestamps: Arc::new(RwLock::new(VecDeque::new())),
            trade_timestamps: Arc::new(RwLock::new(VecDeque::new())),
            running: Arc::new(RwLock::new(false)),
            max_samples: 10000, // Keep last 10k samples
        }
    }
    
    /// Start the performance monitor
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("📊 Starting Performance Monitor");
        *self.running.write().await = true;
        Ok(())
    }
    
    /// Stop the performance monitor
    pub async fn stop(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("🛑 Stopping Performance Monitor");
        *self.running.write().await = false;
        Ok(())
    }
    
    /// Record order latency
    pub async fn record_order_latency(&self, latency_ns: u64) -> Result<(), Box<dyn std::error::Error>> {
        let mut latencies = self.latencies.write().await;
        latencies.push_back(latency_ns);
        
        // Keep only the last max_samples
        if latencies.len() > self.max_samples {
            latencies.pop_front();
        }
        
        Ok(())
    }
    
    /// Record order timestamp
    pub async fn record_order(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut timestamps = self.order_timestamps.write().await;
        timestamps.push_back(Utc::now());
        
        // Keep only timestamps from the last minute
        let cutoff = Utc::now() - chrono::Duration::minutes(1);
        timestamps.retain(|&ts| ts > cutoff);
        
        Ok(())
    }
    
    /// Record trade timestamp
    pub async fn record_trade(&self, _trade: &Trade) -> Result<(), Box<dyn std::error::Error>> {
        let mut timestamps = self.trade_timestamps.write().await;
        timestamps.push_back(Utc::now());
        
        // Keep only timestamps from the last minute
        let cutoff = Utc::now() - chrono::Duration::minutes(1);
        timestamps.retain(|&ts| ts > cutoff);
        
        Ok(())
    }
    
    /// Get current performance metrics
    pub async fn get_metrics(&self) -> PerformanceMetrics {
        let latencies = self.latencies.read().await;
        let order_timestamps = self.order_timestamps.read().await;
        let trade_timestamps = self.trade_timestamps.read().await;
        
        // Calculate orders per second
        let orders_per_second = if order_timestamps.len() > 1 {
            let duration = *order_timestamps.back().unwrap() - order_timestamps.front().unwrap();
            order_timestamps.len() as f64 / duration.num_seconds() as f64
        } else {
            0.0
        };
        
        // Calculate trades per second
        let trades_per_second = if trade_timestamps.len() > 1 {
            let duration = *trade_timestamps.back().unwrap() - trade_timestamps.front().unwrap();
            trade_timestamps.len() as f64 / duration.num_seconds() as f64
        } else {
            0.0
        };
        
        // Calculate latency percentiles
        let mut sorted_latencies: Vec<u64> = latencies.iter().cloned().collect();
        sorted_latencies.sort();
        
        let average_latency_ns = if !sorted_latencies.is_empty() {
            sorted_latencies.iter().sum::<u64>() / sorted_latencies.len() as u64
        } else {
            0
        };
        
        let p50_latency_ns = percentile(&sorted_latencies, 50);
        let p95_latency_ns = percentile(&sorted_latencies, 95);
        let p99_latency_ns = percentile(&sorted_latencies, 99);
        let max_latency_ns = sorted_latencies.last().copied().unwrap_or(0);
        
        PerformanceMetrics {
            timestamp: Utc::now(),
            orders_per_second,
            trades_per_second,
            average_latency_ns,
            p50_latency_ns,
            p95_latency_ns,
            p99_latency_ns,
            max_latency_ns,
            memory_usage_mb: self.get_memory_usage().await,
            cpu_usage_percent: self.get_cpu_usage().await,
            queue_depth: latencies.len(),
        }
    }
    
    /// Get memory usage in MB
    pub async fn get_memory_usage(&self) -> f64 {
        // This is a simplified implementation
        // In production, you would use a proper system monitoring library
        #[cfg(target_os = "linux")]
        {
            if let Ok(contents) = std::fs::read_to_string("/proc/self/status") {
                for line in contents.lines() {
                    if line.starts_with("VmRSS:") {
                        if let Some(kb_str) = line.split_whitespace().nth(1) {
                            if let Ok(kb) = kb_str.parse::<f64>() {
                                return kb / 1024.0; // Convert KB to MB
                            }
                        }
                    }
                }
            }
        }
        
        // Fallback for non-Linux systems
        0.0
    }
    
    /// Get CPU usage percentage
    pub async fn get_cpu_usage(&self) -> f64 {
        // This is a simplified implementation
        // In production, you would use a proper system monitoring library
        // For now, return a placeholder value
        0.0
    }
    
    /// Check if monitor is running
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }
    
    /// Reset all metrics
    pub async fn reset(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut latencies = self.latencies.write().await;
        let mut order_timestamps = self.order_timestamps.write().await;
        let mut trade_timestamps = self.trade_timestamps.write().await;
        
        latencies.clear();
        order_timestamps.clear();
        trade_timestamps.clear();
        
        info!("🔄 Performance metrics reset");
        Ok(())
    }
}

/// Calculate percentile from sorted data
fn percentile(data: &[u64], percentile: u32) -> u64 {
    if data.is_empty() {
        return 0;
    }
    
    let index = (percentile as f64 / 100.0 * (data.len() - 1) as f64).round() as usize;
    data[index.min(data.len() - 1)]
}
