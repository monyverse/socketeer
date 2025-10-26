use super::*;
use crate::models::{OrderSide, Order};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use std::collections::HashMap;

/// Rebalancing Engine
pub struct RebalancingEngine {
    pub trading_engine: Arc<crate::trading::TradingEngine>,
}

impl RebalancingEngine {
    pub fn new(trading_engine: Arc<crate::trading::TradingEngine>) -> Self {
        Self { trading_engine }
    }

    /// Calculate required trades for rebalancing
    pub async fn calculate_rebalancing_trades(&self, portfolio: &Portfolio) -> Result<Vec<RequiredTrade>, Box<dyn std::error::Error>> {
        let mut required_trades = Vec::new();
        let total_value = portfolio.total_value.to_f64().unwrap_or(0.0);
        
        if total_value == 0.0 {
            return Ok(required_trades);
        }

        // Calculate current allocation percentages
        let mut current_allocation: HashMap<String, f64> = HashMap::new();
        for (asset, position) in &portfolio.positions {
            let percentage = (position.current_value.to_f64().unwrap_or(0.0) / total_value) * 100.0;
            current_allocation.insert(asset.clone(), percentage);
        }

        // Calculate required trades for each asset
        for (asset, target_percentage) in &portfolio.target_allocation {
            let current_percentage = current_allocation.get(asset).unwrap_or(&0.0);
            let deviation = target_percentage - current_percentage;
            
            // Only trade if deviation is significant (>1%)
            if deviation.abs() > 1.0 {
                let target_value = total_value * target_percentage / 100.0;
                let current_value = current_allocation.get(asset).unwrap_or(&0.0) * total_value / 100.0;
                let value_difference = target_value - current_value;
                
                if let Some(position) = portfolio.positions.get(asset) {
                    let current_price = position.current_price.to_f64().unwrap_or(0.0);
                    if current_price > 0.0 {
                        let quantity = value_difference / current_price;
                        
                        let trade = RequiredTrade {
                            asset: asset.clone(),
                            side: if quantity > 0.0 { OrderSide::Buy } else { OrderSide::Sell },
                            quantity: Decimal::from_f64(quantity.abs()).unwrap_or(Decimal::ZERO),
                            estimated_price: position.current_price,
                            priority: self.determine_trade_priority(deviation.abs()),
                            reason: format!("Rebalancing: {:.2}% deviation from target", deviation),
                        };
                        
                        required_trades.push(trade);
                    }
                }
            }
        }

        // Sort trades by priority
        required_trades.sort_by(|a, b| {
            let priority_order = |p: &TradePriority| match p {
                TradePriority::Critical => 0,
                TradePriority::High => 1,
                TradePriority::Medium => 2,
                TradePriority::Low => 3,
            };
            priority_order(&a.priority).cmp(&priority_order(&b.priority))
        });

        Ok(required_trades)
    }

    /// Execute rebalancing trades
    pub async fn execute_rebalancing_trades(&self, portfolio: &mut Portfolio, trades: Vec<RequiredTrade>) -> Result<Vec<Order>, Box<dyn std::error::Error>> {
        let mut executed_orders = Vec::new();

        for trade in trades {
            // Check if we have sufficient cash for buy orders
            if trade.side == OrderSide::Buy {
                let required_cash = trade.quantity * trade.estimated_price;
                if required_cash > portfolio.cash_balance {
                    continue; // Skip this trade if insufficient cash
                }
            }

            // Check if we have sufficient position for sell orders
            if trade.side == OrderSide::Sell {
                if let Some(position) = portfolio.positions.get(&trade.asset) {
                    if trade.quantity > position.quantity {
                        continue; // Skip this trade if insufficient position
                    }
                } else {
                    continue; // Skip if no position exists
                }
            }

            // Execute the trade
            let order = self.execute_trade(portfolio, trade).await?;
            if let Some(order) = order {
                executed_orders.push(order);
            }
        }

        Ok(executed_orders)
    }

    /// Execute a single rebalancing trade
    async fn execute_trade(&self, portfolio: &mut Portfolio, trade: RequiredTrade) -> Result<Option<Order>, Box<dyn std::error::Error>> {
        let trade_side = trade.side.clone();
        let order = Order {
            base: crate::models::BaseModel {
                id: Uuid::new_v4(),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            user_id: portfolio.user_id,
            market_id: trade.asset.clone(),
            side: trade_side,
            order_type: crate::models::OrderType::Market,
            quantity: trade.quantity,
            price: None, // Market order
            filled_quantity: Decimal::ZERO,
            remaining_quantity: trade.quantity,
            state: crate::models::OrderState::Pending,
            stop_price: None,
            time_in_force: crate::models::TimeInForce::ImmediateOrCancel,
            post_only: false,
            reduce_only: false,
            iceberg: false,
            iceberg_visible_quantity: None,
            client_order_id: None,
            source: crate::models::OrderSource::System,
            sequence: 0,
            maker_fee_rate: Decimal::ZERO,
            taker_fee_rate: Decimal::ZERO,
            total_fee: Decimal::ZERO,
            fee_currency: "USD".to_string(),
            locked_amount: Decimal::ZERO,
            locked_currency: "USD".to_string(),
            executed_at: None,
            cancelled_at: None,
            cancelled_reason: None,
            cancelled_by: None,
            updated_by: None,
            version: 1,
        };

        // Submit order to trading service
        let create_request = crate::trading::CreateOrderRequest {
            market: trade.asset.clone(),
            side: if trade.quantity > Decimal::ZERO { crate::trading::OrderSide::Buy } else { crate::trading::OrderSide::Sell },
            order_type: crate::trading::OrderType::Market,
            quantity: trade.quantity.abs(),
            price: None,
            stop_price: None,
            time_in_force: "IOC".to_string(),
            post_only: Some(false),
            reduce_only: Some(false),
        };
        
        let order_response = self.trading_engine.create_order(order.user_id, create_request).await?;
        let _order_id = order_response.id;
        
        // Order was created successfully
        // Update portfolio position
        self.update_portfolio_position(portfolio, &trade).await?;

        Ok(Some(order))
    }

    /// Update portfolio position after trade execution
    async fn update_portfolio_position(&self, portfolio: &mut Portfolio, trade: &RequiredTrade) -> Result<(), Box<dyn std::error::Error>> {
        match trade.side {
            OrderSide::Buy => {
                // Add to position
                if let Some(position) = portfolio.positions.get_mut(&trade.asset) {
                    let total_quantity = position.quantity + trade.quantity;
                    let total_cost = (position.quantity * position.average_price) + (trade.quantity * trade.estimated_price);
                    let new_average_price = total_cost / total_quantity;
                    
                    position.quantity = total_quantity;
                    position.average_price = new_average_price;
                    position.current_price = trade.estimated_price;
                    position.current_value = total_quantity * trade.estimated_price;
                    position.unrealized_pnl = position.current_value - total_cost;
                    position.unrealized_pnl_percentage = (position.unrealized_pnl / total_cost * Decimal::from(100)).to_f64().unwrap_or(0.0);
                    position.last_updated = Utc::now();
                } else {
                    // Create new position
                    let position = PortfolioPosition {
                        asset: trade.asset.clone(),
                        quantity: trade.quantity,
                        average_price: trade.estimated_price,
                        current_price: trade.estimated_price,
                        current_value: trade.quantity * trade.estimated_price,
                        unrealized_pnl: Decimal::ZERO,
                        unrealized_pnl_percentage: 0.0,
                        last_updated: Utc::now(),
                    };
                    portfolio.positions.insert(trade.asset.clone(), position);
                }

                // Update cash balance
                portfolio.cash_balance -= trade.quantity * trade.estimated_price;
            }
            OrderSide::Sell => {
                // Remove from position
                if let Some(position) = portfolio.positions.get_mut(&trade.asset) {
                    let sale_value = trade.quantity * trade.estimated_price;
                    let cost_basis = trade.quantity * position.average_price;
                    
                    position.quantity -= trade.quantity;
                    if position.quantity == Decimal::ZERO {
                        // Remove position entirely
                        portfolio.positions.remove(&trade.asset);
                    } else {
                        // Update remaining position
                        position.current_value = position.quantity * trade.estimated_price;
                        position.unrealized_pnl = position.current_value - (position.quantity * position.average_price);
                        position.unrealized_pnl_percentage = (position.unrealized_pnl / (position.quantity * position.average_price) * Decimal::from(100)).to_f64().unwrap_or(0.0);
                        position.last_updated = Utc::now();
                    }

                    // Update cash balance
                    portfolio.cash_balance += sale_value;
                }
            }
        }

        // Recalculate total value
        self.recalculate_portfolio_value(portfolio).await?;
        
        Ok(())
    }

    /// Recalculate portfolio total value
    async fn recalculate_portfolio_value(&self, portfolio: &mut Portfolio) -> Result<(), Box<dyn std::error::Error>> {
        let positions_value: Decimal = portfolio.positions.values()
            .map(|pos| pos.current_value)
            .sum();
        
        portfolio.total_value = portfolio.cash_balance + positions_value;
        portfolio.updated_at = Utc::now();
        
        Ok(())
    }

    /// Determine trade priority based on deviation
    fn determine_trade_priority(&self, deviation: f64) -> TradePriority {
        match deviation {
            d if d > 10.0 => TradePriority::Critical,
            d if d > 5.0 => TradePriority::High,
            d if d > 2.0 => TradePriority::Medium,
            _ => TradePriority::Low,
        }
    }

    /// Check if rebalancing is needed
    pub fn is_rebalancing_needed(&self, portfolio: &Portfolio) -> bool {
        let total_value = portfolio.total_value.to_f64().unwrap_or(0.0);
        if total_value == 0.0 {
            return false;
        }

        let mut total_deviation = 0.0;
        
        // Calculate current allocation percentages
        let mut current_allocation: HashMap<String, f64> = HashMap::new();
        for (asset, position) in &portfolio.positions {
            let percentage = (position.current_value.to_f64().unwrap_or(0.0) / total_value) * 100.0;
            current_allocation.insert(asset.clone(), percentage);
        }

        // Calculate deviations from target
        for (asset, target_percentage) in &portfolio.target_allocation {
            let current_percentage = current_allocation.get(asset).unwrap_or(&0.0);
            let deviation = (target_percentage - current_percentage).abs();
            total_deviation += deviation;
        }

        // Rebalancing needed if total deviation > 5%
        total_deviation > 5.0
    }

    /// Get rebalancing summary
    pub async fn get_rebalancing_summary(&self, portfolio: &Portfolio) -> Result<RebalancingSummary, Box<dyn std::error::Error>> {
        let is_needed = self.is_rebalancing_needed(portfolio);
        let required_trades = if is_needed {
            self.calculate_rebalancing_trades(portfolio).await?
        } else {
            Vec::new()
        };

        let summary = RebalancingSummary {
            portfolio_id: portfolio.id,
            is_rebalancing_needed: is_needed,
            total_deviation: self.calculate_total_deviation(portfolio).await?,
            required_trades_count: required_trades.len(),
            estimated_cost: self.calculate_estimated_cost(&required_trades).await?,
            last_rebalanced: portfolio.last_rebalanced,
        };

        Ok(summary)
    }

    /// Calculate total deviation from target allocation
    async fn calculate_total_deviation(&self, portfolio: &Portfolio) -> Result<f64, Box<dyn std::error::Error>> {
        let total_value = portfolio.total_value.to_f64().unwrap_or(0.0);
        if total_value == 0.0 {
            return Ok(0.0);
        }

        let mut total_deviation = 0.0;
        
        // Calculate current allocation percentages
        let mut current_allocation: HashMap<String, f64> = HashMap::new();
        for (asset, position) in &portfolio.positions {
            let percentage = (position.current_value.to_f64().unwrap_or(0.0) / total_value) * 100.0;
            current_allocation.insert(asset.clone(), percentage);
        }

        // Calculate deviations from target
        for (asset, target_percentage) in &portfolio.target_allocation {
            let current_percentage = current_allocation.get(asset).unwrap_or(&0.0);
            let deviation = (target_percentage - current_percentage).abs();
            total_deviation += deviation;
        }

        Ok(total_deviation)
    }

    /// Calculate estimated cost of rebalancing
    async fn calculate_estimated_cost(&self, trades: &[RequiredTrade]) -> Result<Decimal, Box<dyn std::error::Error>> {
        let total_cost: Decimal = trades.iter()
            .map(|trade| trade.quantity * trade.estimated_price)
            .sum();
        
        Ok(total_cost)
    }
}

/// Rebalancing Summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebalancingSummary {
    pub portfolio_id: Uuid,
    pub is_rebalancing_needed: bool,
    pub total_deviation: f64,
    pub required_trades_count: usize,
    pub estimated_cost: Decimal,
    pub last_rebalanced: Option<DateTime<Utc>>,
}

/// Rebalancing Strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebalancingStrategy {
    pub name: String,
    pub description: String,
    pub threshold: f64, // Deviation threshold for rebalancing
    pub frequency: RebalancingFrequency,
    pub max_trades_per_rebalancing: usize,
    pub cost_threshold: Decimal, // Maximum cost for rebalancing
}

/// Rebalancing History
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebalancingHistory {
    pub id: Uuid,
    pub portfolio_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub trades_executed: Vec<RequiredTrade>,
    pub total_cost: Decimal,
    pub deviation_before: f64,
    pub deviation_after: f64,
    pub success: bool,
}
