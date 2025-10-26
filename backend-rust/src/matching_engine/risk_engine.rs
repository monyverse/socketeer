//! Risk Management Engine for High-Frequency Trading
//! 
//! This module implements real-time risk management for the matching engine,
//! including position limits, order size limits, and trading frequency controls.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn, error};

use crate::shared_memory::SharedOrder;
use crate::models::OrderSide;

/// Risk Limits Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskLimits {
    pub max_position_size: Decimal,
    pub max_daily_loss: Decimal,
    pub max_order_value: Decimal,
    pub max_trades_per_second: u32,
    pub max_orders_per_second: u32,
}

/// User Position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPosition {
    pub user_id: Uuid,
    pub market: String,
    pub long_quantity: Decimal,
    pub short_quantity: Decimal,
    pub average_long_price: Decimal,
    pub average_short_price: Decimal,
    pub unrealized_pnl: Decimal,
    pub realized_pnl: Decimal,
    pub last_update: DateTime<Utc>,
}

/// Trading Activity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingActivity {
    pub user_id: Uuid,
    pub orders_last_second: u32,
    pub trades_last_second: u32,
    pub last_order_time: DateTime<Utc>,
    pub last_trade_time: DateTime<Utc>,
    pub daily_pnl: Decimal,
    pub daily_volume: Decimal,
}

/// Risk Violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RiskViolation {
    PositionLimitExceeded {
        user_id: Uuid,
        market: String,
        current_position: Decimal,
        limit: Decimal,
    },
    OrderValueExceeded {
        user_id: Uuid,
        order_value: Decimal,
        limit: Decimal,
    },
    DailyLossExceeded {
        user_id: Uuid,
        current_loss: Decimal,
        limit: Decimal,
    },
    TradingFrequencyExceeded {
        user_id: Uuid,
        orders_per_second: u32,
        limit: u32,
    },
    TradeFrequencyExceeded {
        user_id: Uuid,
        trades_per_second: u32,
        limit: u32,
    },
}

/// Risk Engine
pub struct RiskEngine {
    limits: RiskLimits,
    positions: Arc<RwLock<HashMap<(Uuid, String), UserPosition>>>,
    activity: Arc<RwLock<HashMap<Uuid, TradingActivity>>>,
    daily_stats: Arc<RwLock<HashMap<Uuid, DailyStats>>>,
}

/// Daily Statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DailyStats {
    date: chrono::NaiveDate,
    total_pnl: Decimal,
    total_volume: Decimal,
    total_trades: u32,
    total_orders: u32,
}

impl RiskEngine {
    /// Create a new risk engine
    pub fn new(limits: RiskLimits) -> Self {
        info!("🛡️ Initializing Risk Engine with limits: {:?}", limits);
        
        Self {
            limits,
            positions: Arc::new(RwLock::new(HashMap::new())),
            activity: Arc::new(RwLock::new(HashMap::new())),
            daily_stats: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Check if an order passes risk checks
    pub async fn check_order_risk(&self, order: &SharedOrder) -> Result<bool, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();
        
        // Check order value limit
        if let Some(price) = order.price {
            let order_value = price * order.quantity;
            if order_value > self.limits.max_order_value {
                warn!("⚠️ Order value {} exceeds limit {} for user {}", 
                    order_value, self.limits.max_order_value, order.user_id);
                return Ok(false);
            }
        }
        
        // Check trading frequency
        if !self.check_trading_frequency(order.user_id).await? {
            warn!("⚠️ Trading frequency exceeded for user {}", order.user_id);
            return Ok(false);
        }
        
        // Check position limits
        if !self.check_position_limits(order).await? {
            warn!("⚠️ Position limits exceeded for user {} in market {}", 
                order.user_id, order.market);
            return Ok(false);
        }
        
        // Check daily loss limits
        if !self.check_daily_loss_limits(order.user_id).await? {
            warn!("⚠️ Daily loss limit exceeded for user {}", order.user_id);
            return Ok(false);
        }
        
        let latency = start_time.elapsed().as_nanos();
        debug!("🛡️ Risk check completed in {}ns for order {}", latency, order.id);
        
        Ok(true)
    }
    
    /// Update position after trade
    pub async fn update_position(&self, user_id: Uuid, market: String, 
                                side: OrderSide, quantity: Decimal, price: Decimal) -> Result<(), Box<dyn std::error::Error>> {
        let mut positions = self.positions.write().await;
        let key = (user_id, market.clone());
        
        let position = positions.entry(key).or_insert_with(|| UserPosition {
            user_id,
            market: market,
            long_quantity: Decimal::ZERO,
            short_quantity: Decimal::ZERO,
            average_long_price: Decimal::ZERO,
            average_short_price: Decimal::ZERO,
            unrealized_pnl: Decimal::ZERO,
            realized_pnl: Decimal::ZERO,
            last_update: Utc::now(),
        });
        
        match side {
            OrderSide::Buy => {
                // Update long position
                let total_value = position.long_quantity * position.average_long_price + quantity * price;
                position.long_quantity += quantity;
                if position.long_quantity > Decimal::ZERO {
                    position.average_long_price = total_value / position.long_quantity;
                }
            }
            OrderSide::Sell => {
                // Update short position
                let total_value = position.short_quantity * position.average_short_price + quantity * price;
                position.short_quantity += quantity;
                if position.short_quantity > Decimal::ZERO {
                    position.average_short_price = total_value / position.short_quantity;
                }
            }
        }
        
        position.last_update = Utc::now();
        
        Ok(())
    }
    
    /// Update trading activity
    pub async fn update_activity(&self, user_id: Uuid, is_trade: bool) -> Result<(), Box<dyn std::error::Error>> {
        let mut activity = self.activity.write().await;
        let now = Utc::now();
        
        let user_activity = activity.entry(user_id).or_insert_with(|| TradingActivity {
            user_id,
            orders_last_second: 0,
            trades_last_second: 0,
            last_order_time: now,
            last_trade_time: now,
            daily_pnl: Decimal::ZERO,
            daily_volume: Decimal::ZERO,
        });
        
        // Reset counters if more than 1 second has passed
        if (now - user_activity.last_order_time).num_milliseconds() > 1000 {
            user_activity.orders_last_second = 0;
        }
        if (now - user_activity.last_trade_time).num_milliseconds() > 1000 {
            user_activity.trades_last_second = 0;
        }
        
        if is_trade {
            user_activity.trades_last_second += 1;
            user_activity.last_trade_time = now;
        } else {
            user_activity.orders_last_second += 1;
            user_activity.last_order_time = now;
        }
        
        Ok(())
    }
    
    /// Check trading frequency limits
    async fn check_trading_frequency(&self, user_id: Uuid) -> Result<bool, Box<dyn std::error::Error>> {
        let activity = self.activity.read().await;
        
        if let Some(user_activity) = activity.get(&user_id) {
            let now = Utc::now();
            
            // Check order frequency
            if (now - user_activity.last_order_time).num_milliseconds() <= 1000 {
                if user_activity.orders_last_second >= self.limits.max_orders_per_second {
                    return Ok(false);
                }
            }
            
            // Check trade frequency
            if (now - user_activity.last_trade_time).num_milliseconds() <= 1000 {
                if user_activity.trades_last_second >= self.limits.max_trades_per_second {
                    return Ok(false);
                }
            }
        }
        
        Ok(true)
    }
    
    /// Check position limits
    async fn check_position_limits(&self, order: &SharedOrder) -> Result<bool, Box<dyn std::error::Error>> {
        let positions = self.positions.read().await;
        let key = (order.user_id, order.market.clone());
        
        if let Some(position) = positions.get(&key) {
            let current_position = position.long_quantity - position.short_quantity;
            let new_position = match order.side {
                OrderSide::Buy => current_position + order.quantity,
                OrderSide::Sell => current_position - order.quantity,
            };
            
            if new_position.abs() > self.limits.max_position_size {
                return Ok(false);
            }
        } else {
            // New position
            if order.quantity > self.limits.max_position_size {
                return Ok(false);
            }
        }
        
        Ok(true)
    }
    
    /// Check daily loss limits
    async fn check_daily_loss_limits(&self, user_id: Uuid) -> Result<bool, Box<dyn std::error::Error>> {
        let activity = self.activity.read().await;
        
        if let Some(user_activity) = activity.get(&user_id) {
            if user_activity.daily_pnl < -self.limits.max_daily_loss {
                return Ok(false);
            }
        }
        
        Ok(true)
    }
    
    /// Get user position
    pub async fn get_position(&self, user_id: Uuid, market: &str) -> Option<UserPosition> {
        let positions = self.positions.read().await;
        positions.get(&(user_id, market.to_string())).cloned()
    }
    
    /// Get all positions for a user
    pub async fn get_user_positions(&self, user_id: Uuid) -> Vec<UserPosition> {
        let positions = self.positions.read().await;
        positions.values()
            .filter(|p| p.user_id == user_id)
            .cloned()
            .collect()
    }
    
    /// Get trading activity for a user
    pub async fn get_user_activity(&self, user_id: Uuid) -> Option<TradingActivity> {
        let activity = self.activity.read().await;
        activity.get(&user_id).cloned()
    }
    
    /// Get risk limits
    pub fn get_limits(&self) -> &RiskLimits {
        &self.limits
    }
    
    /// Update risk limits
    pub fn update_limits(&mut self, limits: RiskLimits) {
        info!("🛡️ Updating risk limits: {:?}", limits);
        self.limits = limits;
    }
    
    /// Reset daily statistics
    pub async fn reset_daily_stats(&self) -> Result<(), Box<dyn std::error::Error>> {
        let today = Utc::now().date_naive();
        let mut daily_stats = self.daily_stats.write().await;
        
        // Remove old daily stats
        daily_stats.retain(|_, stats| stats.date == today);
        
        info!("📊 Reset daily statistics for {}", today);
        Ok(())
    }
    
    /// Get risk engine statistics
    pub async fn get_stats(&self) -> RiskEngineStats {
        let positions = self.positions.read().await;
        let activity = self.activity.read().await;
        
        RiskEngineStats {
            total_users: activity.len(),
            total_positions: positions.len(),
            active_positions: positions.values().filter(|p| p.long_quantity > Decimal::ZERO || p.short_quantity > Decimal::ZERO).count(),
            timestamp: Utc::now(),
        }
    }
}

/// Risk Engine Statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskEngineStats {
    pub total_users: usize,
    pub total_positions: usize,
    pub active_positions: usize,
    pub timestamp: DateTime<Utc>,
}
