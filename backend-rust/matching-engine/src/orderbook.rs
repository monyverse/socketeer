use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

use crate::matching::OrderSide;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: Uuid,
    pub user_id: Uuid,
    pub market_id: String,
    pub side: OrderSide,
    pub price: Decimal,
    pub quantity: Decimal,
    pub filled_quantity: Decimal,
    pub remaining_quantity: Decimal,
    pub timestamp: DateTime<Utc>,
    pub sequence: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: Decimal,
    pub total_quantity: Decimal,
    pub order_count: u32,
    pub orders: Vec<Order>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    pub market_id: String,
    pub sequence: u64,
    pub timestamp: DateTime<Utc>,
    pub bids: Vec<PriceLevel>,
    pub asks: Vec<PriceLevel>,
    pub last_price: Option<Decimal>,
    pub last_quantity: Option<Decimal>,
    pub last_timestamp: Option<DateTime<Utc>>,
}

pub struct OrderBook {
    market_id: String,
    bids: Arc<RwLock<BTreeMap<Decimal, PriceLevel>>>,
    asks: Arc<RwLock<BTreeMap<Decimal, PriceLevel>>>,
    sequence: Arc<RwLock<u64>>,
    last_price: Arc<RwLock<Option<Decimal>>>,
    last_quantity: Arc<RwLock<Option<Decimal>>>,
    last_timestamp: Arc<RwLock<Option<DateTime<Utc>>>>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            market_id: String::new(),
            bids: Arc::new(RwLock::new(BTreeMap::new())),
            asks: Arc::new(RwLock::new(BTreeMap::new())),
            sequence: Arc::new(RwLock::new(0)),
            last_price: Arc::new(RwLock::new(None)),
            last_quantity: Arc::new(RwLock::new(None)),
            last_timestamp: Arc::new(RwLock::new(None)),
        }
    }

    pub fn set_market_id(&mut self, market_id: String) {
        self.market_id = market_id;
    }

    pub fn add_order(&mut self, order: Order) -> Result<(), OrderBookError> {
        let mut sequence = self.sequence.write();
        *sequence += 1;
        let order_sequence = *sequence;
        drop(sequence);

        let mut order = order;
        order.sequence = order_sequence;

        match order.side {
            OrderSide::Buy => {
                let mut bids = self.bids.write();
                let price_level = bids.entry(order.price).or_insert_with(|| PriceLevel {
                    price: order.price,
                    total_quantity: Decimal::ZERO,
                    order_count: 0,
                    orders: Vec::new(),
                });

                price_level.total_quantity += order.remaining_quantity;
                price_level.order_count += 1;
                price_level.orders.push(order);
            }
            OrderSide::Sell => {
                let mut asks = self.asks.write();
                let price_level = asks.entry(order.price).or_insert_with(|| PriceLevel {
                    price: order.price,
                    total_quantity: Decimal::ZERO,
                    order_count: 0,
                    orders: Vec::new(),
                });

                price_level.total_quantity += order.remaining_quantity;
                price_level.order_count += 1;
                price_level.orders.push(order);
            }
        }

        Ok(())
    }

    pub fn remove_order(
        &mut self,
        order_id: Uuid,
        side: OrderSide,
        price: Decimal,
    ) -> Result<Order, OrderBookError> {
        match side {
            OrderSide::Buy => {
                let mut bids = self.bids.write();
                if let Some(price_level) = bids.get_mut(&price) {
                    if let Some(index) = price_level.orders.iter().position(|o| o.id == order_id) {
                        let order = price_level.orders.remove(index);
                        price_level.total_quantity -= order.remaining_quantity;
                        price_level.order_count -= 1;

                        if price_level.orders.is_empty() {
                            bids.remove(&price);
                        }

                        return Ok(order);
                    }
                }
            }
            OrderSide::Sell => {
                let mut asks = self.asks.write();
                if let Some(price_level) = asks.get_mut(&price) {
                    if let Some(index) = price_level.orders.iter().position(|o| o.id == order_id) {
                        let order = price_level.orders.remove(index);
                        price_level.total_quantity -= order.remaining_quantity;
                        price_level.order_count -= 1;

                        if price_level.orders.is_empty() {
                            asks.remove(&price);
                        }

                        return Ok(order);
                    }
                }
            }
        }

        Err(OrderBookError::OrderNotFound)
    }

    pub fn update_order(
        &mut self,
        order_id: Uuid,
        side: OrderSide,
        price: Decimal,
        new_quantity: Decimal,
    ) -> Result<Order, OrderBookError> {
        match side {
            OrderSide::Buy => {
                let mut bids = self.bids.write();
                if let Some(price_level) = bids.get_mut(&price) {
                    if let Some(order) = price_level.orders.iter_mut().find(|o| o.id == order_id) {
                        let quantity_diff = new_quantity - order.remaining_quantity;
                        order.remaining_quantity = new_quantity;
                        price_level.total_quantity += quantity_diff;
                        return Ok(order.clone());
                    }
                }
            }
            OrderSide::Sell => {
                let mut asks = self.asks.write();
                if let Some(price_level) = asks.get_mut(&price) {
                    if let Some(order) = price_level.orders.iter_mut().find(|o| o.id == order_id) {
                        let quantity_diff = new_quantity - order.remaining_quantity;
                        order.remaining_quantity = new_quantity;
                        price_level.total_quantity += quantity_diff;
                        return Ok(order.clone());
                    }
                }
            }
        }

        Err(OrderBookError::OrderNotFound)
    }

    pub fn get_best_bid(&self) -> Option<Decimal> {
        self.bids.read().keys().next_back().copied()
    }

    pub fn get_best_ask(&self) -> Option<Decimal> {
        self.asks.read().keys().next().copied()
    }

    pub fn get_spread(&self) -> Option<Decimal> {
        let best_bid = self.get_best_bid()?;
        let best_ask = self.get_best_ask()?;
        Some(best_ask - best_bid)
    }

    pub fn get_snapshot(&self, depth: usize) -> OrderBookSnapshot {
        let bids = self.bids.read();
        let asks = self.asks.read();
        let sequence = *self.sequence.read();
        let last_price = *self.last_price.read();
        let last_quantity = *self.last_quantity.read();
        let last_timestamp = *self.last_timestamp.read();

        let bid_levels: Vec<PriceLevel> = bids.values().rev().take(depth).cloned().collect();

        let ask_levels: Vec<PriceLevel> = asks.values().take(depth).cloned().collect();

        OrderBookSnapshot {
            market_id: self.market_id.clone(),
            sequence,
            timestamp: Utc::now(),
            bids: bid_levels,
            asks: ask_levels,
            last_price,
            last_quantity,
            last_timestamp,
        }
    }

    pub fn update_last_trade(&mut self, price: Decimal, quantity: Decimal) {
        *self.last_price.write() = Some(price);
        *self.last_quantity.write() = Some(quantity);
        *self.last_timestamp.write() = Some(Utc::now());
    }

    pub fn get_depth(&self) -> (usize, usize) {
        let bid_count = self.bids.read().len();
        let ask_count = self.asks.read().len();
        (bid_count, ask_count)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OrderBookError {
    #[error("Order not found")]
    OrderNotFound,
    #[error("Invalid order")]
    InvalidOrder,
    #[error("Insufficient liquidity")]
    InsufficientLiquidity,
}
