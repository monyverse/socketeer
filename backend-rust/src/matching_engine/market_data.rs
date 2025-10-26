//! Market Data Publisher for High-Frequency Trading
//! 
//! This module implements real-time market data dissemination for the matching engine,
//! including order book updates, trade notifications, and ticker data.

use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::sync::broadcast;
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

use crate::models::OrderSide;
use super::order_book::{OrderBookSnapshot, Trade};

/// Market Data Event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketDataEvent {
    OrderBookUpdate {
        market: String,
        bids: Vec<super::order_book::PriceLevel>,
        asks: Vec<super::order_book::PriceLevel>,
        timestamp: DateTime<Utc>,
        sequence: u64,
    },
    Trade {
        market: String,
        price: Decimal,
        quantity: Decimal,
        side: OrderSide,
        timestamp: DateTime<Utc>,
        trade_id: Uuid,
        sequence: u64,
    },
    Ticker {
        market: String,
        last_price: Decimal,
        bid: Decimal,
        ask: Decimal,
        volume_24h: Decimal,
        change_24h: Decimal,
        timestamp: DateTime<Utc>,
        sequence: u64,
    },
}

/// Market Data Publisher
pub struct MarketDataPublisher {
    tx: broadcast::Sender<MarketDataEvent>,
    subscribers: Arc<RwLock<std::collections::HashMap<String, broadcast::Sender<MarketDataEvent>>>>,
    running: Arc<RwLock<bool>>,
}

impl MarketDataPublisher {
    /// Create a new market data publisher
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(10000); // 10k event buffer
        
        Self {
            tx,
            subscribers: Arc::new(RwLock::new(std::collections::HashMap::new())),
            running: Arc::new(RwLock::new(false)),
        }
    }
    
    /// Start the market data publisher
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("📡 Starting Market Data Publisher");
        *self.running.write().await = true;
        Ok(())
    }
    
    /// Stop the market data publisher
    pub async fn stop(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("🛑 Stopping Market Data Publisher");
        *self.running.write().await = false;
        Ok(())
    }
    
    /// Subscribe to market data events
    pub async fn subscribe(&self, market: &str) -> broadcast::Receiver<MarketDataEvent> {
        let mut subscribers = self.subscribers.write().await;
        
        if !subscribers.contains_key(market) {
            let (tx, _) = broadcast::channel(1000);
            subscribers.insert(market.to_string(), tx);
        }
        
        subscribers[market].subscribe()
    }
    
    /// Publish order book update
    pub async fn publish_order_book_update(&self, snapshot: &OrderBookSnapshot) -> Result<(), Box<dyn std::error::Error>> {
        let event = MarketDataEvent::OrderBookUpdate {
            market: snapshot.market.clone(),
            bids: snapshot.bids.clone(),
            asks: snapshot.asks.clone(),
            timestamp: snapshot.timestamp,
            sequence: snapshot.sequence,
        };
        
        // Publish to main channel
        if let Err(e) = self.tx.send(event.clone()) {
            warn!("⚠️ Failed to publish order book update: {}", e);
        }
        
        // Publish to market-specific subscribers
        let subscribers = self.subscribers.read().await;
        if let Some(tx) = subscribers.get(&snapshot.market) {
            if let Err(e) = tx.send(event) {
                warn!("⚠️ Failed to publish to market subscribers: {}", e);
            }
        }
        
        debug!("📊 Published order book update for {}: {} bids, {} asks", 
            snapshot.market, snapshot.bids.len(), snapshot.asks.len());
        
        Ok(())
    }
    
    /// Publish trade
    pub async fn publish_trade(&self, trade: &Trade) -> Result<(), Box<dyn std::error::Error>> {
        let event = MarketDataEvent::Trade {
            market: trade.market.clone(),
            price: trade.price,
            quantity: trade.quantity,
            side: trade.side.clone(),
            timestamp: trade.timestamp,
            trade_id: trade.trade_id,
            sequence: trade.sequence,
        };
        
        // Publish to main channel
        if let Err(e) = self.tx.send(event.clone()) {
            warn!("⚠️ Failed to publish trade: {}", e);
        }
        
        // Publish to market-specific subscribers
        let subscribers = self.subscribers.read().await;
        if let Some(tx) = subscribers.get(&trade.market) {
            if let Err(e) = tx.send(event) {
                warn!("⚠️ Failed to publish trade to market subscribers: {}", e);
            }
        }
        
        debug!("💱 Published trade: {} {} @ {} for {}", 
            trade.quantity, trade.market, trade.price, trade.trade_id);
        
        Ok(())
    }
    
    /// Publish ticker update
    pub async fn publish_ticker(&self, market: &str, last_price: Decimal, 
                               bid: Decimal, ask: Decimal, volume_24h: Decimal, 
                               change_24h: Decimal) -> Result<(), Box<dyn std::error::Error>> {
        let event = MarketDataEvent::Ticker {
            market: market.to_string(),
            last_price,
            bid,
            ask,
            volume_24h,
            change_24h,
            timestamp: Utc::now(),
            sequence: 0, // TODO: Implement sequence tracking
        };
        
        // Publish to main channel
        if let Err(e) = self.tx.send(event.clone()) {
            warn!("⚠️ Failed to publish ticker: {}", e);
        }
        
        // Publish to market-specific subscribers
        let subscribers = self.subscribers.read().await;
        if let Some(tx) = subscribers.get(market) {
            if let Err(e) = tx.send(event) {
                warn!("⚠️ Failed to publish ticker to market subscribers: {}", e);
            }
        }
        
        debug!("📈 Published ticker for {}: {} (bid: {}, ask: {})", 
            market, last_price, bid, ask);
        
        Ok(())
    }
    
    /// Get subscriber count
    pub async fn get_subscriber_count(&self) -> usize {
        self.tx.receiver_count()
    }
    
    /// Get market subscriber count
    pub async fn get_market_subscriber_count(&self, market: &str) -> usize {
        let subscribers = self.subscribers.read().await;
        subscribers.get(market).map(|tx| tx.receiver_count()).unwrap_or(0)
    }
    
    /// Check if publisher is running
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }
}
