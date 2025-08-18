use super::*;
use crate::models::{Order, OrderSide, OrderType};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use std::collections::HashMap;

/// Portfolio Operations
pub struct PortfolioOperations {
    pub trading_service: Arc<crate::trading::TradingService>,
}

impl PortfolioOperations {
    pub fn new(trading_service: Arc<crate::trading::TradingService>) -> Self {
        Self { trading_service }
    }

    /// Add position to portfolio
    pub async fn add_position(&self, portfolio: &mut Portfolio, asset: String, quantity: Decimal, price: Decimal) -> Result<(), Box<dyn std::error::Error>> {
        let current_value = quantity * price;
        
        let position = if let Some(existing_position) = portfolio.positions.get_mut(&asset) {
            // Update existing position
            let total_quantity = existing_position.quantity + quantity;
            let total_cost = (existing_position.quantity * existing_position.average_price) + (quantity * price);
            let new_average_price = total_cost / total_quantity;
            
            existing_position.quantity = total_quantity;
            existing_position.average_price = new_average_price;
            existing_position.current_price = price;
            existing_position.current_value = total_quantity * price;
            existing_position.unrealized_pnl = existing_position.current_value - total_cost;
            existing_position.unrealized_pnl_percentage = (existing_position.unrealized_pnl / total_cost * Decimal::from(100)).to_f64().unwrap_or(0.0);
            existing_position.last_updated = Utc::now();
            
            existing_position.clone()
        } else {
            // Create new position
            let position = PortfolioPosition {
                asset: asset.clone(),
                quantity,
                average_price: price,
                current_price: price,
                current_value,
                unrealized_pnl: Decimal::ZERO,
                unrealized_pnl_percentage: 0.0,
                last_updated: Utc::now(),
            };
            
            portfolio.positions.insert(asset.clone(), position.clone());
            position
        };

        // Update portfolio cash balance
        portfolio.cash_balance -= current_value;
        
        // Recalculate total value
        self.recalculate_portfolio_value(portfolio).await?;
        
        Ok(())
    }

    /// Remove position from portfolio
    pub async fn remove_position(&self, portfolio: &mut Portfolio, asset: String, quantity: Decimal, price: Decimal) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(position) = portfolio.positions.get_mut(&asset) {
            if quantity > position.quantity {
                return Err("Insufficient quantity to remove".into());
            }

            let sale_value = quantity * price;
            let cost_basis = quantity * position.average_price;
            let realized_pnl = sale_value - cost_basis;

            // Update position
            position.quantity -= quantity;
            if position.quantity == Decimal::ZERO {
                // Remove position entirely
                portfolio.positions.remove(&asset);
            } else {
                // Update remaining position
                position.current_value = position.quantity * price;
                position.unrealized_pnl = position.current_value - (position.quantity * position.average_price);
                position.unrealized_pnl_percentage = (position.unrealized_pnl / (position.quantity * position.average_price) * Decimal::from(100)).to_f64().unwrap_or(0.0);
                position.last_updated = Utc::now();
            }

            // Update portfolio cash balance
            portfolio.cash_balance += sale_value;
            
            // Recalculate total value
            self.recalculate_portfolio_value(portfolio).await?;
            
            Ok(())
        } else {
            Err("Position not found".into())
        }
    }

    /// Update position prices
    pub async fn update_prices(&self, portfolio: &mut Portfolio, prices: HashMap<String, Decimal>) -> Result<(), Box<dyn std::error::Error>> {
        for (asset, price) in prices {
            if let Some(position) = portfolio.positions.get_mut(&asset) {
                position.current_price = price;
                position.current_value = position.quantity * price;
                position.unrealized_pnl = position.current_value - (position.quantity * position.average_price);
                position.unrealized_pnl_percentage = (position.unrealized_pnl / (position.quantity * position.average_price) * Decimal::from(100)).to_f64().unwrap_or(0.0);
                position.last_updated = Utc::now();
            }
        }

        // Recalculate total value
        self.recalculate_portfolio_value(portfolio).await?;
        
        Ok(())
    }

    /// Execute trade for portfolio
    pub async fn execute_trade(&self, portfolio: &mut Portfolio, asset: String, side: OrderSide, quantity: Decimal, price: Decimal) -> Result<(), Box<dyn std::error::Error>> {
        match side {
            OrderSide::Buy => {
                self.add_position(portfolio, asset, quantity, price).await?;
            }
            OrderSide::Sell => {
                self.remove_position(portfolio, asset, quantity, price).await?;
            }
        }

        Ok(())
    }

    /// Get portfolio summary
    pub async fn get_portfolio_summary(&self, portfolio: &Portfolio) -> Result<PortfolioSummary, Box<dyn std::error::Error>> {
        let total_positions = portfolio.positions.len();
        let total_unrealized_pnl: Decimal = portfolio.positions.values()
            .map(|pos| pos.unrealized_pnl)
            .sum();
        
        let total_realized_pnl = Decimal::ZERO; // TODO: Track realized PnL
        
        let top_positions: Vec<PortfolioPosition> = portfolio.positions.values()
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .filter(|pos| pos.current_value > Decimal::ZERO)
            .collect();

        let summary = PortfolioSummary {
            portfolio_id: portfolio.id,
            total_value: portfolio.total_value,
            cash_balance: portfolio.cash_balance,
            total_positions,
            total_unrealized_pnl,
            total_realized_pnl,
            top_positions,
            last_updated: portfolio.updated_at,
        };

        Ok(summary)
    }

    /// Calculate portfolio metrics
    pub async fn calculate_metrics(&self, portfolio: &Portfolio) -> Result<PortfolioMetrics, Box<dyn std::error::Error>> {
        let total_value = portfolio.total_value.to_f64().unwrap_or(0.0);
        let cash_percentage = if total_value > 0.0 {
            (portfolio.cash_balance.to_f64().unwrap_or(0.0) / total_value) * 100.0
        } else {
            0.0
        };

        let total_unrealized_pnl: Decimal = portfolio.positions.values()
            .map(|pos| pos.unrealized_pnl)
            .sum();

        let total_unrealized_pnl_percentage = if total_value > 0.0 {
            (total_unrealized_pnl.to_f64().unwrap_or(0.0) / total_value) * 100.0
        } else {
            0.0
        };

        let metrics = PortfolioMetrics {
            portfolio_id: portfolio.id,
            total_value,
            cash_percentage,
            total_unrealized_pnl: total_unrealized_pnl.to_f64().unwrap_or(0.0),
            total_unrealized_pnl_percentage,
            position_count: portfolio.positions.len(),
            diversification_score: self.calculate_diversification_score(portfolio).await?,
            risk_score: self.calculate_risk_score(portfolio).await?,
        };

        Ok(metrics)
    }

    // Internal methods
    async fn recalculate_portfolio_value(&self, portfolio: &mut Portfolio) -> Result<(), Box<dyn std::error::Error>> {
        let positions_value: Decimal = portfolio.positions.values()
            .map(|pos| pos.current_value)
            .sum();
        
        portfolio.total_value = portfolio.cash_balance + positions_value;
        portfolio.updated_at = Utc::now();
        
        Ok(())
    }

    async fn calculate_diversification_score(&self, portfolio: &Portfolio) -> Result<f64, Box<dyn std::error::Error>> {
        if portfolio.positions.is_empty() {
            return Ok(0.0);
        }

        let total_value = portfolio.total_value.to_f64().unwrap_or(0.0);
        if total_value == 0.0 {
            return Ok(0.0);
        }

        // Calculate Herfindahl-Hirschman Index (HHI)
        let hhi: f64 = portfolio.positions.values()
            .map(|pos| {
                let weight = pos.current_value.to_f64().unwrap_or(0.0) / total_value;
                weight * weight
            })
            .sum();

        // Convert HHI to diversification score (0-1, higher is more diversified)
        let diversification_score = 1.0 - hhi;
        Ok(diversification_score)
    }

    async fn calculate_risk_score(&self, portfolio: &Portfolio) -> Result<f64, Box<dyn std::error::Error>> {
        // TODO: Implement actual risk scoring
        // This would typically involve:
        // 1. Volatility calculation
        // 2. Beta calculation
        // 3. Correlation analysis
        // 4. Concentration risk
        
        Ok(0.5) // Placeholder: medium risk
    }
}

/// Portfolio Summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioSummary {
    pub portfolio_id: Uuid,
    pub total_value: Decimal,
    pub cash_balance: Decimal,
    pub total_positions: usize,
    pub total_unrealized_pnl: Decimal,
    pub total_realized_pnl: Decimal,
    pub top_positions: Vec<PortfolioPosition>,
    pub last_updated: DateTime<Utc>,
}

/// Portfolio Metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioMetrics {
    pub portfolio_id: Uuid,
    pub total_value: f64,
    pub cash_percentage: f64,
    pub total_unrealized_pnl: f64,
    pub total_unrealized_pnl_percentage: f64,
    pub position_count: usize,
    pub diversification_score: f64,
    pub risk_score: f64,
}

/// Rebalancing Job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebalancingJob {
    pub id: Uuid,
    pub portfolio_id: Uuid,
    pub status: RebalancingStatus,
    pub current_allocation: HashMap<String, PortfolioPosition>,
    pub target_allocation: HashMap<String, f64>,
    pub required_trades: Vec<RequiredTrade>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// Required Trade for Rebalancing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequiredTrade {
    pub asset: String,
    pub side: OrderSide,
    pub quantity: Decimal,
    pub estimated_price: Decimal,
    pub priority: TradePriority,
    pub reason: String,
}

/// Trade Priority
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TradePriority {
    Low,
    Medium,
    High,
    Critical,
}

/// Portfolio Position Update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionUpdate {
    pub asset: String,
    pub quantity_change: Decimal,
    pub price: Decimal,
    pub timestamp: DateTime<Utc>,
    pub source: PositionUpdateSource,
}

/// Position Update Source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PositionUpdateSource {
    Manual,
    Trade,
    Rebalancing,
    Dividend,
    Split,
    Merger,
}
