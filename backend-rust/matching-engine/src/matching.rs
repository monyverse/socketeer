use async_channel::{Receiver, Sender};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::metrics::Metrics;
use crate::orderbook::{Order as OrderBookOrder, OrderBook, OrderBookError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderType {
    Market,
    Limit,
    StopLoss,
    TakeProfit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: Uuid,
    pub user_id: Uuid,
    pub market_id: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub price: Option<Decimal>,
    pub quantity: Decimal,
    pub filled_quantity: Decimal,
    pub remaining_quantity: Decimal,
    pub timestamp: DateTime<Utc>,
    pub stop_price: Option<Decimal>,
    pub time_in_force: TimeInForce,
    pub post_only: bool,
    pub reduce_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TimeInForce {
    GoodTillCancel,
    ImmediateOrCancel,
    FillOrKill,
    GoodTillDate(DateTime<Utc>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: Uuid,
    pub market_id: String,
    pub maker_order_id: Uuid,
    pub taker_order_id: Uuid,
    pub maker_user_id: Uuid,
    pub taker_user_id: Uuid,
    pub side: OrderSide,
    pub price: Decimal,
    pub quantity: Decimal,
    pub fee: Decimal,
    pub timestamp: DateTime<Utc>,
    pub sequence: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderUpdate {
    pub order_id: Uuid,
    pub user_id: Uuid,
    pub market_id: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub price: Option<Decimal>,
    pub quantity: Decimal,
    pub filled_quantity: Decimal,
    pub remaining_quantity: Decimal,
    pub status: OrderStatus,
    pub timestamp: DateTime<Utc>,
    pub trades: Vec<Trade>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderStatus {
    Pending,
    Open,
    PartiallyFilled,
    Filled,
    Cancelled,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MatchingEvent {
    OrderReceived(Order),
    OrderCancelled {
        order_id: Uuid,
        user_id: Uuid,
    },
    OrderUpdated(OrderUpdate),
    TradeExecuted(Trade),
    MarketDataUpdate {
        market_id: String,
        price: Decimal,
        quantity: Decimal,
    },
}

pub struct MatchingEngine {
    orderbook: Arc<OrderBook>,
    metrics: Arc<Metrics>,
    order_queue: VecDeque<Order>,
    trades: VecDeque<Trade>,
    sequence: u64,
}

impl MatchingEngine {
    pub fn new(orderbook: Arc<OrderBook>, metrics: Arc<Metrics>) -> Self {
        Self {
            orderbook,
            metrics,
            order_queue: VecDeque::new(),
            trades: VecDeque::new(),
            sequence: 0,
        }
    }

    pub async fn run(mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Matching engine started");

        loop {
            // Process orders in batches for better performance
            let batch_size = 1000;
            let mut processed = 0;

            while processed < batch_size && !self.order_queue.is_empty() {
                if let Some(order) = self.order_queue.pop_front() {
                    match self.process_order(order).await {
                        Ok(_) => {
                            processed += 1;
                            self.metrics.increment_orders_processed();
                        }
                        Err(e) => {
                            error!("Error processing order: {}", e);
                            self.metrics.increment_order_errors();
                        }
                    }
                }
            }

            // Yield control to other tasks
            tokio::task::yield_now().await;
        }
    }

    pub async fn process_order(&mut self, mut order: Order) -> Result<Vec<Trade>, MatchingError> {
        let start_time = std::time::Instant::now();

        // Validate order
        self.validate_order(&order)?;

        // Handle different order types
        match order.order_type {
            OrderType::Market => self.process_market_order(&mut order).await,
            OrderType::Limit => self.process_limit_order(&mut order).await,
            OrderType::StopLoss => self.process_stop_order(&mut order).await,
            OrderType::TakeProfit => self.process_take_profit_order(&mut order).await,
        }?;

        let processing_time = start_time.elapsed();
        self.metrics.record_order_processing_time(processing_time);

        Ok(self.trades.drain(..).collect())
    }

    async fn process_market_order(&mut self, order: &mut Order) -> Result<(), MatchingError> {
        match order.side {
            OrderSide::Buy => {
                // Market buy - match against asks
                let mut remaining = order.remaining_quantity;
                let mut total_cost = Decimal::ZERO;

                while remaining > Decimal::ZERO {
                    let best_ask = self.orderbook.get_best_ask();
                    if let Some(ask_price) = best_ask {
                        let ask_level = self.get_ask_level(ask_price)?;
                        if ask_level.is_empty() {
                            break;
                        }

                        let fill_quantity =
                            std::cmp::min(remaining, ask_level[0].remaining_quantity);
                        let fill_price = ask_price;

                        // Execute trade
                        let trade =
                            self.execute_trade(&ask_level[0], order, fill_price, fill_quantity)?;

                        self.trades.push_back(trade);
                        total_cost += fill_price * fill_quantity;
                        remaining -= fill_quantity;

                        // Update order
                        order.filled_quantity += fill_quantity;
                        order.remaining_quantity -= fill_quantity;

                        // Update orderbook
                        self.update_orderbook_order(&ask_level[0], fill_quantity)?;
                    } else {
                        // No liquidity
                        return Err(MatchingError::InsufficientLiquidity);
                    }
                }

                if order.remaining_quantity > Decimal::ZERO {
                    return Err(MatchingError::InsufficientLiquidity);
                }
            }
            OrderSide::Sell => {
                // Market sell - match against bids
                let mut remaining = order.remaining_quantity;
                let mut total_proceeds = Decimal::ZERO;

                while remaining > Decimal::ZERO {
                    let best_bid = self.orderbook.get_best_bid();
                    if let Some(bid_price) = best_bid {
                        let bid_level = self.get_bid_level(bid_price)?;
                        if bid_level.is_empty() {
                            break;
                        }

                        let fill_quantity =
                            std::cmp::min(remaining, bid_level[0].remaining_quantity);
                        let fill_price = bid_price;

                        // Execute trade
                        let trade =
                            self.execute_trade(order, &bid_level[0], fill_price, fill_quantity)?;

                        self.trades.push_back(trade);
                        total_proceeds += fill_price * fill_quantity;
                        remaining -= fill_quantity;

                        // Update order
                        order.filled_quantity += fill_quantity;
                        order.remaining_quantity -= fill_quantity;

                        // Update orderbook
                        self.update_orderbook_order(&bid_level[0], fill_quantity)?;
                    } else {
                        // No liquidity
                        return Err(MatchingError::InsufficientLiquidity);
                    }
                }

                if order.remaining_quantity > Decimal::ZERO {
                    return Err(MatchingError::InsufficientLiquidity);
                }
            }
        }

        Ok(())
    }

    async fn process_limit_order(&mut self, order: &mut Order) -> Result<(), MatchingError> {
        // Try to match immediately
        let trades = self.try_match_order(order).await?;

        if !trades.is_empty() {
            self.trades.extend(trades);
        }

        // If order still has remaining quantity, add to orderbook
        if order.remaining_quantity > Decimal::ZERO {
            let orderbook_order = OrderBookOrder {
                id: order.id,
                user_id: order.user_id,
                market_id: order.market_id.clone(),
                side: order.side.clone(),
                price: order.price.unwrap(),
                quantity: order.quantity,
                filled_quantity: order.filled_quantity,
                remaining_quantity: order.remaining_quantity,
                timestamp: order.timestamp,
                sequence: 0,
            };

            self.orderbook.add_order(orderbook_order)?;
        }

        Ok(())
    }

    async fn process_stop_order(&mut self, order: &mut Order) -> Result<(), MatchingError> {
        // Check if stop condition is met
        if let Some(stop_price) = order.stop_price {
            let current_price = match order.side {
                OrderSide::Buy => self.orderbook.get_best_ask(),
                OrderSide::Sell => self.orderbook.get_best_bid(),
            };

            if let Some(price) = current_price {
                let triggered = match order.side {
                    OrderSide::Buy => price >= stop_price,
                    OrderSide::Sell => price <= stop_price,
                };

                if triggered {
                    // Convert to market order and process
                    order.order_type = OrderType::Market;
                    return self.process_market_order(order).await;
                }
            }
        }

        // Add to orderbook as limit order
        self.process_limit_order(order).await
    }

    async fn process_take_profit_order(&mut self, order: &mut Order) -> Result<(), MatchingError> {
        // Similar to stop order but opposite trigger condition
        if let Some(take_profit_price) = order.price {
            let current_price = match order.side {
                OrderSide::Buy => self.orderbook.get_best_ask(),
                OrderSide::Sell => self.orderbook.get_best_bid(),
            };

            if let Some(price) = current_price {
                let triggered = match order.side {
                    OrderSide::Buy => price <= take_profit_price,
                    OrderSide::Sell => price >= take_profit_price,
                };

                if triggered {
                    // Convert to market order and process
                    order.order_type = OrderType::Market;
                    return self.process_market_order(order).await;
                }
            }
        }

        // Add to orderbook as limit order
        self.process_limit_order(order).await
    }

    async fn try_match_order(&mut self, order: &mut Order) -> Result<Vec<Trade>, MatchingError> {
        let mut trades = Vec::new();
        let mut remaining = order.remaining_quantity;

        while remaining > Decimal::ZERO {
            let (best_price, best_level) = match order.side {
                OrderSide::Buy => {
                    let price = self.orderbook.get_best_ask()?;
                    let level = self.get_ask_level(price)?;
                    (price, level)
                }
                OrderSide::Sell => {
                    let price = self.orderbook.get_best_bid()?;
                    let level = self.get_bid_level(price)?;
                    (price, level)
                }
            };

            if level.is_empty() {
                break;
            }

            let opposite_order = &level[0];
            let can_match = match order.side {
                OrderSide::Buy => best_price <= order.price.unwrap(),
                OrderSide::Sell => best_price >= order.price.unwrap(),
            };

            if !can_match {
                break;
            }

            let fill_quantity = std::cmp::min(remaining, opposite_order.remaining_quantity);
            let fill_price = best_price;

            // Execute trade
            let trade = match order.side {
                OrderSide::Buy => {
                    self.execute_trade(opposite_order, order, fill_price, fill_quantity)?
                }
                OrderSide::Sell => {
                    self.execute_trade(order, opposite_order, fill_price, fill_quantity)?
                }
            };

            trades.push(trade);
            remaining -= fill_quantity;

            // Update order
            order.filled_quantity += fill_quantity;
            order.remaining_quantity -= fill_quantity;

            // Update orderbook
            self.update_orderbook_order(opposite_order, fill_quantity)?;
        }

        Ok(trades)
    }

    fn execute_trade(
        &mut self,
        maker_order: &OrderBookOrder,
        taker_order: &Order,
        price: Decimal,
        quantity: Decimal,
    ) -> Result<Trade, MatchingError> {
        self.sequence += 1;

        let trade = Trade {
            id: Uuid::new_v4(),
            market_id: taker_order.market_id.clone(),
            maker_order_id: maker_order.id,
            taker_order_id: taker_order.id,
            maker_user_id: maker_order.user_id,
            taker_user_id: taker_order.user_id,
            side: taker_order.side.clone(),
            price,
            quantity,
            fee: Decimal::ZERO, // Calculate based on fee structure
            timestamp: Utc::now(),
            sequence: self.sequence,
        };

        // Update market data
        self.orderbook.update_last_trade(price, quantity);

        // Record metrics
        self.metrics.record_trade(price, quantity);

        Ok(trade)
    }

    fn validate_order(&self, order: &Order) -> Result<(), MatchingError> {
        if order.quantity <= Decimal::ZERO {
            return Err(MatchingError::InvalidOrder(
                "Quantity must be positive".into(),
            ));
        }

        if let OrderType::Limit = order.order_type {
            if order.price.is_none() {
                return Err(MatchingError::InvalidOrder(
                    "Limit orders must have a price".into(),
                ));
            }
        }

        if let Some(price) = order.price {
            if price <= Decimal::ZERO {
                return Err(MatchingError::InvalidOrder("Price must be positive".into()));
            }
        }

        Ok(())
    }

    fn get_bid_level(&self, price: Decimal) -> Result<Vec<OrderBookOrder>, MatchingError> {
        // Get bid level from orderbook
        let bids = self.orderbook.bids.read();
        if let Some(price_level) = bids.get(&price) {
            Ok(price_level.orders.clone())
        } else {
            Ok(Vec::new())
        }
    }

    fn get_ask_level(&self, price: Decimal) -> Result<Vec<OrderBookOrder>, MatchingError> {
        // Get ask level from orderbook
        let asks = self.orderbook.asks.read();
        if let Some(price_level) = asks.get(&price) {
            Ok(price_level.orders.clone())
        } else {
            Ok(Vec::new())
        }
    }

    fn update_orderbook_order(
        &mut self,
        order: &OrderBookOrder,
        fill_quantity: Decimal,
    ) -> Result<(), MatchingError> {
        // Update orderbook order after fill
        let mut orderbook_order = order.clone();
        orderbook_order.remaining_quantity -= fill_quantity;

        if orderbook_order.remaining_quantity <= Decimal::ZERO {
            // Remove order completely
            self.orderbook
                .remove_order(order.id, order.side.clone(), order.price)?;
        } else {
            // Update order quantity
            self.orderbook.update_order(
                order.id,
                order.side.clone(),
                order.price,
                orderbook_order.remaining_quantity,
            )?;
        }

        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MatchingError {
    #[error("Invalid order: {0}")]
    InvalidOrder(String),
    #[error("Insufficient liquidity")]
    InsufficientLiquidity,
    #[error("Order not found")]
    OrderNotFound,
    #[error("Orderbook error: {0}")]
    OrderBookError(#[from] OrderBookError),
}
