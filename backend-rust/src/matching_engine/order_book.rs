//! High-Performance Order Book Implementation
//! 
//! This module implements a ultra-low latency order book with price-time priority
//! for high-frequency trading applications.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

use crate::shared_memory::SharedOrder;
use crate::models::{OrderSide, OrderType};
use crate::trading::OrderStatus;

/// Order Book Entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookEntry {
    pub order_id: Uuid,
    pub user_id: Uuid,
    pub price: Decimal,
    pub quantity: Decimal,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub timestamp: DateTime<Utc>,
    pub sequence: u64,
}

/// Price Level in Order Book
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: Decimal,
    pub total_quantity: Decimal,
    pub order_count: u32,
    pub orders: Vec<OrderBookEntry>,
}

/// Trade Result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub trade_id: Uuid,
    pub market: String,
    pub price: Decimal,
    pub quantity: Decimal,
    pub side: OrderSide,
    pub maker_order_id: Uuid,
    pub taker_order_id: Uuid,
    pub maker_user_id: Uuid,
    pub taker_user_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub sequence: u64,
}

/// Order Book Snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    pub market: String,
    pub bids: Vec<PriceLevel>,
    pub asks: Vec<PriceLevel>,
    pub last_price: Option<Decimal>,
    pub last_trade_time: Option<DateTime<Utc>>,
    pub timestamp: DateTime<Utc>,
    pub sequence: u64,
}

/// High-Performance Order Book
pub struct OrderBook {
    market: String,
    tick_size: Decimal,
    lot_size: Decimal,
    
    // Price-time priority order books
    bids: Arc<RwLock<BTreeMap<Decimal, Vec<OrderBookEntry>>>>, // Highest price first
    asks: Arc<RwLock<BTreeMap<Decimal, Vec<OrderBookEntry>>>>, // Lowest price first
    
    // Order lookup for fast cancellation
    orders: Arc<RwLock<HashMap<Uuid, OrderBookEntry>>>,
    
    // Market data
    last_price: Arc<RwLock<Option<Decimal>>>,
    last_trade_time: Arc<RwLock<Option<DateTime<Utc>>>>,
    
    // Sequence number for ordering
    sequence: std::sync::atomic::AtomicU64,
}

impl Clone for OrderBook {
    fn clone(&self) -> Self {
        Self {
            market: self.market.clone(),
            tick_size: self.tick_size,
            lot_size: self.lot_size,
            bids: Arc::clone(&self.bids),
            asks: Arc::clone(&self.asks),
            orders: Arc::clone(&self.orders),
            last_price: Arc::clone(&self.last_price),
            last_trade_time: Arc::clone(&self.last_trade_time),
            sequence: std::sync::atomic::AtomicU64::new(self.sequence.load(std::sync::atomic::Ordering::Relaxed)),
        }
    }
}

impl OrderBook {
    /// Create a new order book
    pub fn new(market: String, tick_size: Decimal, lot_size: Decimal) -> Self {
        info!("📊 Creating order book for market: {}", market);
        
        Self {
            market,
            tick_size,
            lot_size,
            bids: Arc::new(RwLock::new(BTreeMap::new())),
            asks: Arc::new(RwLock::new(BTreeMap::new())),
            orders: Arc::new(RwLock::new(HashMap::new())),
            last_price: Arc::new(RwLock::new(None)),
            last_trade_time: Arc::new(RwLock::new(None)),
            sequence: std::sync::atomic::AtomicU64::new(0),
        }
    }
    
    /// Match an order against the order book
    pub async fn match_order(&self, order: &SharedOrder) -> Result<Vec<Trade>, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();
        let mut trades = Vec::new();
        
        // Validate order
        self.validate_order(order)?;
        
        // Convert to order book entry
        let entry = OrderBookEntry {
            order_id: order.id,
            user_id: order.user_id,
            price: order.price.unwrap_or(Decimal::ZERO),
            quantity: order.quantity,
            side: order.side.clone(),
            order_type: order.order_type.clone(),
            timestamp: order.timestamp,
            sequence: order.sequence,
        };
        
        // Add order to lookup
        {
            let mut orders = self.orders.write().await;
            orders.insert(order.id, entry.clone());
        }
        
        // Match based on order type
        match order.order_type {
            OrderType::Market => {
                trades = self.match_market_order(&entry).await?;
            }
            OrderType::Limit => {
                trades = self.match_limit_order(&entry).await?;
            }
            OrderType::StopLoss => {
                trades = self.match_stop_loss_order(&entry).await?;
            }
            OrderType::TakeProfit => {
                trades = self.match_take_profit_order(&entry).await?;
            }
            OrderType::StopLossLimit | OrderType::TakeProfitLimit => {
                // These order types are not yet implemented
                trades = Vec::new();
            }
        }
        
        // Update last price and trade time
        if let Some(trade) = trades.last() {
            *self.last_price.write().await = Some(trade.price);
            *self.last_trade_time.write().await = Some(trade.timestamp);
        }
        
        let latency = start_time.elapsed().as_nanos();
        debug!("⚡ Order matching completed in {}ns: {} trades", latency, trades.len());
        
        Ok(trades)
    }
    
    /// Match a market order
    async fn match_market_order(&self, entry: &OrderBookEntry) -> Result<Vec<Trade>, Box<dyn std::error::Error>> {
        let mut trades = Vec::new();
        let mut remaining_quantity = entry.quantity;
        
        // Get the opposite side order book
        let opposite_book = if entry.side == OrderSide::Buy {
            &self.asks
        } else {
            &self.bids
        };
        
        // We need to work with a copy of the data to avoid borrowing issues
        let mut book_data = opposite_book.read().await;
        let mut price_levels: Vec<_> = if entry.side == OrderSide::Buy {
            book_data.iter().map(|(price, orders)| (*price, orders.clone())).collect()
        } else {
            book_data.iter().rev().map(|(price, orders)| (*price, orders.clone())).collect()
        };
        drop(book_data); // Release the read lock
        
        // Process price levels
        for (price, mut orders) in price_levels {
            if remaining_quantity <= Decimal::ZERO {
                break;
            }
            
            // Match against orders at this price level
            let mut i = 0;
            while i < orders.len() && remaining_quantity > Decimal::ZERO {
                let maker_order = &orders[i];
                
                // Calculate trade quantity
                let trade_quantity = std::cmp::min(remaining_quantity, maker_order.quantity);
                
                // Create trade
                let trade = Trade {
                    trade_id: Uuid::new_v4(),
                    market: self.market.clone(),
                    price,
                    quantity: trade_quantity,
                    side: entry.side.clone(),
                    maker_order_id: maker_order.order_id,
                    taker_order_id: entry.order_id,
                    maker_user_id: maker_order.user_id,
                    taker_user_id: entry.user_id,
                    timestamp: Utc::now(),
                    sequence: self.sequence.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                };
                
                trades.push(trade);
                
                // Update quantities
                remaining_quantity -= trade_quantity;
                
                // Update or remove maker order
                if maker_order.quantity <= trade_quantity {
                    // Remove order completely
                    orders.remove(i);
                } else {
                    // Update order quantity
                    orders[i].quantity -= trade_quantity;
                    i += 1;
                }
            }
            
            // Update the order book with the modified orders
            let mut book = opposite_book.write().await;
            if orders.is_empty() {
                book.remove(&price);
            } else {
                book.insert(price, orders);
            }
        }
        
        // Remove the market order from lookup (it's fully executed)
        {
            let mut orders = self.orders.write().await;
            orders.remove(&entry.order_id);
        }
        
        Ok(trades)
    }
    
    /// Match a limit order
    async fn match_limit_order(&self, entry: &OrderBookEntry) -> Result<Vec<Trade>, Box<dyn std::error::Error>> {
        let mut trades = Vec::new();
        
        // Get the opposite side order book
        let opposite_book = if entry.side == OrderSide::Buy {
            &self.asks
        } else {
            &self.bids
        };
        
        let mut book = opposite_book.write().await;
        
        // Check if we can match at the limit price
        let can_match = if entry.side == OrderSide::Buy {
            // Can buy if ask price <= limit price
            book.keys().next().map_or(false, |ask_price| ask_price <= &entry.price)
        } else {
            // Can sell if bid price >= limit price
            book.keys().next_back().map_or(false, |bid_price| bid_price >= &entry.price)
        };
        
        if can_match {
            // Match immediately
            trades = self.match_market_order(entry).await?;
        } else {
            // Add to order book
            let book_to_add = if entry.side == OrderSide::Buy {
                &self.bids
            } else {
                &self.asks
            };
            
            let mut book = book_to_add.write().await;
            book.entry(entry.price).or_insert_with(Vec::new).push(entry.clone());
        }
        
        Ok(trades)
    }
    
    /// Match a stop loss order
    async fn match_stop_loss_order(&self, entry: &OrderBookEntry) -> Result<Vec<Trade>, Box<dyn std::error::Error>> {
        // For now, treat as market order
        // TODO: Implement proper stop loss logic
        self.match_market_order(entry).await
    }
    
    /// Match a take profit order
    async fn match_take_profit_order(&self, entry: &OrderBookEntry) -> Result<Vec<Trade>, Box<dyn std::error::Error>> {
        // For now, treat as market order
        // TODO: Implement proper take profit logic
        self.match_market_order(entry).await
    }
    
    /// Cancel an order
    pub async fn cancel_order(&self, order_id: Uuid) -> Result<bool, Box<dyn std::error::Error>> {
        // Get order details
        let order = {
            let orders = self.orders.read().await;
            orders.get(&order_id).cloned()
        };
        
        if let Some(order) = order {
            // Remove from order book
            let book = if order.side == OrderSide::Buy {
                &self.bids
            } else {
                &self.asks
            };
            
            let mut book = book.write().await;
            if let Some(orders) = book.get_mut(&order.price) {
                orders.retain(|o| o.order_id != order_id);
                if orders.is_empty() {
                    book.remove(&order.price);
                }
            }
            
            // Remove from lookup
            {
                let mut orders = self.orders.write().await;
                orders.remove(&order_id);
            }
            
            info!("❌ Cancelled order: {}", order_id);
            Ok(true)
        } else {
            Ok(false)
        }
    }
    
    /// Get order book snapshot
    pub async fn get_snapshot(&self) -> Result<OrderBookSnapshot, Box<dyn std::error::Error>> {
        let bids = {
            let book = self.bids.read().await;
            book.iter()
                .rev() // Highest price first
                .take(10) // Top 10 levels
                .map(|(price, orders)| {
                    let total_quantity: Decimal = orders.iter().map(|o| o.quantity).sum();
                    PriceLevel {
                        price: *price,
                        total_quantity,
                        order_count: orders.len() as u32,
                        orders: orders.clone(),
                    }
                })
                .collect()
        };
        
        let asks = {
            let book = self.asks.read().await;
            book.iter()
                .take(10) // Top 10 levels
                .map(|(price, orders)| {
                    let total_quantity: Decimal = orders.iter().map(|o| o.quantity).sum();
                    PriceLevel {
                        price: *price,
                        total_quantity,
                        order_count: orders.len() as u32,
                        orders: orders.clone(),
                    }
                })
                .collect()
        };
        
        let last_price = *self.last_price.read().await;
        let last_trade_time = *self.last_trade_time.read().await;
        
        Ok(OrderBookSnapshot {
            market: self.market.clone(),
            bids,
            asks,
            last_price,
            last_trade_time,
            timestamp: Utc::now(),
            sequence: self.sequence.load(std::sync::atomic::Ordering::Relaxed),
        })
    }
    
    /// Validate order
    fn validate_order(&self, order: &SharedOrder) -> Result<(), Box<dyn std::error::Error>> {
        // Check quantity
        if order.quantity <= Decimal::ZERO {
            return Err("Order quantity must be positive".into());
        }
        
        if order.quantity < self.lot_size {
            return Err(format!("Order quantity {} is below minimum lot size {}", 
                order.quantity, self.lot_size).into());
        }
        
        // Check price for limit orders
        if order.order_type == OrderType::Limit {
            if let Some(price) = order.price {
                if price <= Decimal::ZERO {
                    return Err("Limit order price must be positive".into());
                }
                
                // Check tick size
                let remainder = price % self.tick_size;
                if remainder != Decimal::ZERO {
                    return Err(format!("Price {} is not aligned with tick size {}", 
                        price, self.tick_size).into());
                }
            } else {
                return Err("Limit orders must have a price".into());
            }
        }
        
        Ok(())
    }
    
    /// Get market name
    pub fn get_market(&self) -> &str {
        &self.market
    }
    
    /// Get tick size
    pub fn get_tick_size(&self) -> Decimal {
        self.tick_size
    }
    
    /// Get lot size
    pub fn get_lot_size(&self) -> Decimal {
        self.lot_size
    }
}
