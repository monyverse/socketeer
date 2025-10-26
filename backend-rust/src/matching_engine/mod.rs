//! High-Frequency Trading Matching Engine
//! 
//! This module implements a ultra-low latency matching engine designed for
//! high-frequency trading with the following features:
//! 
//! - Nanosecond latency order matching
//! - Price-time priority order book
//! - Market making capabilities
//! - Real-time market data dissemination
//! - Risk management and position tracking
//! - Shared memory communication for maximum performance

pub mod order_book;
pub mod risk_engine;
pub mod market_data;
pub mod performance_monitor;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, error, debug};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::shared_memory::{SharedOrder, SharedOrderUpdate, get_shared_memory};
use crate::models::{OrderSide, OrderType};
use crate::trading::OrderStatus;

/// Matching Engine Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchingEngineConfig {
    pub max_order_book_depth: usize,
    pub tick_size: Decimal,
    pub lot_size: Decimal,
    pub max_order_size: Decimal,
    pub min_order_size: Decimal,
    pub price_precision: u32,
    pub quantity_precision: u32,
    pub enable_market_making: bool,
    pub market_making_spread: Decimal,
    pub risk_limits: risk_engine::RiskLimits,
    pub performance_monitoring: bool,
}

/// Matching Engine Statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchingEngineStats {
    pub total_orders_processed: u64,
    pub total_trades_executed: u64,
    pub average_latency_ns: u64,
    pub max_latency_ns: u64,
    pub orders_per_second: f64,
    pub trades_per_second: f64,
    pub uptime_seconds: u64,
    pub memory_usage_mb: f64,
    pub cpu_usage_percent: f64,
    pub markets: Vec<String>,
    pub active_orders: usize,
}

/// Main Matching Engine
pub struct MatchingEngine {
    config: MatchingEngineConfig,
    order_books: Arc<RwLock<std::collections::HashMap<String, order_book::OrderBook>>>,
    risk_engine: Arc<risk_engine::RiskEngine>,
    performance_monitor: Arc<performance_monitor::PerformanceMonitor>,
    market_data_publisher: Arc<market_data::MarketDataPublisher>,
    shared_memory: Arc<crate::shared_memory::SharedMemoryBridge>,
    stats: Arc<RwLock<MatchingEngineStats>>,
    start_time: DateTime<Utc>,
    running: Arc<RwLock<bool>>,
}

impl MatchingEngine {
    /// Create a new matching engine instance
    pub fn new(config: MatchingEngineConfig) -> Self {
        info!("🚀 Initializing High-Frequency Trading Matching Engine");
        
        let risk_engine = Arc::new(risk_engine::RiskEngine::new(config.risk_limits.clone()));
        let performance_monitor = Arc::new(performance_monitor::PerformanceMonitor::new());
        let market_data_publisher = Arc::new(market_data::MarketDataPublisher::new());
        let shared_memory = get_shared_memory();
        
        let stats = Arc::new(RwLock::new(MatchingEngineStats {
            total_orders_processed: 0,
            total_trades_executed: 0,
            average_latency_ns: 0,
            max_latency_ns: 0,
            orders_per_second: 0.0,
            trades_per_second: 0.0,
            uptime_seconds: 0,
            memory_usage_mb: 0.0,
            cpu_usage_percent: 0.0,
            markets: Vec::new(),
            active_orders: 0,
        }));
        
        Self {
            config,
            order_books: Arc::new(RwLock::new(std::collections::HashMap::new())),
            risk_engine,
            performance_monitor,
            market_data_publisher,
            shared_memory,
            stats,
            start_time: Utc::now(),
            running: Arc::new(RwLock::new(false)),
        }
    }
    
    /// Start the matching engine
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("🎯 Starting Matching Engine...");
        
        *self.running.write().await = true;
        
        // Start performance monitoring
        if self.config.performance_monitoring {
            self.performance_monitor.start().await?;
        }
        
        // Start market data publisher
        self.market_data_publisher.start().await?;
        
        // Start order processing loop
        self.start_order_processing_loop().await?;
        
        info!("✅ Matching Engine started successfully");
        Ok(())
    }
    
    /// Stop the matching engine
    pub async fn stop(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("🛑 Stopping Matching Engine...");
        
        *self.running.write().await = false;
        
        // Stop performance monitoring
        if self.config.performance_monitoring {
            self.performance_monitor.stop().await?;
        }
        
        // Stop market data publisher
        self.market_data_publisher.stop().await?;
        
        info!("✅ Matching Engine stopped successfully");
        Ok(())
    }
    
    /// Process orders from shared memory (ultra-low latency)
    async fn start_order_processing_loop(&self) -> Result<(), Box<dyn std::error::Error>> {
        let shared_memory = self.shared_memory.clone();
        let order_books = self.order_books.clone();
        let risk_engine = self.risk_engine.clone();
        let performance_monitor = self.performance_monitor.clone();
        let market_data_publisher = self.market_data_publisher.clone();
        let stats = self.stats.clone();
        let running = self.running.clone();
        
        tokio::spawn(async move {
            info!("🔄 Starting order processing loop");
            
            while *running.read().await {
                let start_time = std::time::Instant::now();
                
                // Get orders from shared memory
                let orders = shared_memory.get_orders();
                let orders_count = orders.len();
                
                for order in orders {
                    // Process order with nanosecond precision
                    if let Err(e) = Self::process_order_internal(
                        &order,
                        &order_books,
                        &risk_engine,
                        &performance_monitor,
                        &market_data_publisher,
                        &stats,
                    ).await {
                        error!("❌ Failed to process order: {}", e);
                    }
                }
                
                // Update performance metrics
                let latency = start_time.elapsed().as_nanos() as u64;
                let mut stats_guard = stats.write().await;
                stats_guard.total_orders_processed += orders_count as u64;
                stats_guard.average_latency_ns = 
                    (stats_guard.average_latency_ns + latency) / 2;
                stats_guard.max_latency_ns = stats_guard.max_latency_ns.max(latency);
                
                // Small delay to prevent busy waiting
                tokio::time::sleep(tokio::time::Duration::from_nanos(100)).await;
            }
        });
        
        Ok(())
    }
    
    /// Process a single order with ultra-low latency
    async fn process_order_internal(
        order: &SharedOrder,
        order_books: &Arc<RwLock<std::collections::HashMap<String, order_book::OrderBook>>>,
        risk_engine: &Arc<risk_engine::RiskEngine>,
        performance_monitor: &Arc<performance_monitor::PerformanceMonitor>,
        market_data_publisher: &Arc<market_data::MarketDataPublisher>,
        stats: &Arc<RwLock<MatchingEngineStats>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();
        
        // Risk check
        if !risk_engine.check_order_risk(order).await? {
            warn!("⚠️ Order rejected by risk engine: {}", order.id);
            return Ok(());
        }
        
        // Get or create order book for market and match order
        let matches = {
            let mut books = order_books.write().await;
            if !books.contains_key(&order.market) {
                books.insert(order.market.clone(), order_book::OrderBook::new(
                    order.market.clone(),
                    Decimal::new(1, 2), // 0.01 tick size
                    Decimal::new(1, 0), // 1.0 lot size
                ));
            }
            
            let order_book = books.get(&order.market).unwrap();
            order_book.match_order(order).await?
        };
        
        // Process matches
        for trade in matches {
            // Update risk engine
            risk_engine.update_position(
                trade.taker_user_id,
                trade.market.clone(),
                trade.side.clone(),
                trade.quantity,
                trade.price,
            ).await?;
            
            // Update activity
            risk_engine.update_activity(trade.taker_user_id, true).await?;
            risk_engine.update_activity(trade.maker_user_id, true).await?;
            
            // Update statistics
            let mut stats_guard = stats.write().await;
            stats_guard.total_trades_executed += 1;
            
            // Publish market data
            market_data_publisher.publish_trade(&trade).await?;
            
            // Update performance metrics
            performance_monitor.record_trade(&trade).await?;
        }
        
        // Publish order book update
        let order_book_snapshot = {
            let books = order_books.read().await;
            let order_book = books.get(&order.market).unwrap();
            order_book.get_snapshot().await?
        };
        market_data_publisher.publish_order_book_update(&order_book_snapshot).await?;
        
        // Record performance
        let latency = start_time.elapsed().as_nanos() as u64;
        performance_monitor.record_order_latency(latency).await?;
        performance_monitor.record_order().await?;
        
        debug!("⚡ Order processed in {}ns: {}", latency, order.id);
        
        Ok(())
    }
    
    /// Get matching engine statistics
    pub async fn get_stats(&self) -> MatchingEngineStats {
        let mut stats = self.stats.read().await.clone();
        stats.uptime_seconds = (Utc::now() - self.start_time).num_seconds() as u64;
        
        // Get system metrics
        if self.config.performance_monitoring {
            let metrics = self.performance_monitor.get_metrics().await;
            stats.orders_per_second = metrics.orders_per_second;
            stats.trades_per_second = metrics.trades_per_second;
            stats.average_latency_ns = metrics.average_latency_ns;
            stats.max_latency_ns = metrics.max_latency_ns;
            stats.memory_usage_mb = metrics.memory_usage_mb;
            stats.cpu_usage_percent = metrics.cpu_usage_percent;
        }
        
        // Get markets
        let books = self.order_books.read().await;
        stats.markets = books.keys().cloned().collect();
        
        // Get active orders count
        stats.active_orders = books.values()
            .map(|book| book.get_market())
            .collect::<Vec<_>>()
            .len();
        
        stats
    }
    
    /// Get order book for a market
    pub async fn get_order_book(&self, market: &str) -> Option<order_book::OrderBookSnapshot> {
        let books = self.order_books.read().await;
        books.get(market)?.get_snapshot().await.ok()
    }
    
    /// Get all markets
    pub async fn get_markets(&self) -> Vec<String> {
        let books = self.order_books.read().await;
        books.keys().cloned().collect()
    }
    
    /// Add market
    pub async fn add_market(&self, market: String, tick_size: Decimal, lot_size: Decimal) {
        let mut books = self.order_books.write().await;
        books.insert(market.clone(), order_book::OrderBook::new(market.clone(), tick_size, lot_size));
        info!("📈 Added market: {}", market);
    }
    
    /// Remove market
    pub async fn remove_market(&self, market: &str) {
        let mut books = self.order_books.write().await;
        if books.remove(market).is_some() {
            info!("📉 Removed market: {}", market);
        }
    }
    
    /// Cancel order
    pub async fn cancel_order(&self, market: &str, order_id: Uuid) -> Result<bool, Box<dyn std::error::Error>> {
        let books = self.order_books.read().await;
        if let Some(book) = books.get(market) {
            book.cancel_order(order_id).await
        } else {
            Ok(false)
        }
    }
    
    /// Get risk engine statistics
    pub async fn get_risk_stats(&self) -> risk_engine::RiskEngineStats {
        self.risk_engine.get_stats().await
    }
    
    /// Get performance metrics
    pub async fn get_performance_metrics(&self) -> performance_monitor::PerformanceMetrics {
        self.performance_monitor.get_metrics().await
    }
    
    /// Check if engine is running
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }
}

impl Default for MatchingEngineConfig {
    fn default() -> Self {
        Self {
            max_order_book_depth: 1000,
            tick_size: Decimal::new(1, 2), // 0.01
            lot_size: Decimal::new(1, 0),  // 1.0
            max_order_size: Decimal::new(1000000, 0), // 1,000,000
            min_order_size: Decimal::new(1, 0),       // 1
            price_precision: 8,
            quantity_precision: 8,
            enable_market_making: true,
            market_making_spread: Decimal::new(1, 1), // 0.1
            risk_limits: risk_engine::RiskLimits {
                max_position_size: Decimal::new(100000, 0), // 100,000
                max_daily_loss: Decimal::new(10000, 0),     // 10,000
                max_order_value: Decimal::new(1000000, 0),  // 1,000,000
                max_trades_per_second: 10000,
                max_orders_per_second: 50000,
            },
            performance_monitoring: true,
        }
    }
}
