use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use tracing::{info, warn, error};

use crate::models::{Order, OrderSide};
use crate::models::trade::Trade;
use crate::database::Database;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub id: Uuid,
    pub user_id: Uuid,
    pub market: String,
    pub side: PositionSide,
    pub quantity: Decimal,
    pub average_price: Decimal,
    pub unrealized_pnl: Decimal,
    pub realized_pnl: Decimal,
    pub margin_used: Decimal,
    pub leverage: Decimal,
    pub liquidation_price: Option<Decimal>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PositionSide {
    Long,
    Short,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionUpdate {
    pub user_id: Uuid,
    pub market: String,
    pub quantity_change: Decimal,
    pub price: Decimal,
    pub side: OrderSide,
    pub trade_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionRisk {
    pub position_id: Uuid,
    pub user_id: Uuid,
    pub market: String,
    pub risk_score: f64,
    pub exposure: Decimal,
    pub concentration_risk: f64,
    pub volatility_risk: f64,
    pub correlation_risk: f64,
    pub margin_ratio: f64,
    pub liquidation_risk: f64,
    pub updated_at: DateTime<Utc>,
}

pub struct PositionMonitor {
    database: Database,
    positions: Arc<RwLock<std::collections::HashMap<Uuid, Position>>>,
    position_risks: Arc<RwLock<std::collections::HashMap<Uuid, PositionRisk>>>,
    market_prices: Arc<RwLock<std::collections::HashMap<String, Decimal>>>,
}

impl PositionMonitor {
    pub fn new(database: Database) -> Self {
        Self {
            database,
            positions: Arc::new(RwLock::new(std::collections::HashMap::new())),
            position_risks: Arc::new(RwLock::new(std::collections::HashMap::new())),
            market_prices: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Update position based on trade execution
    pub async fn update_position(&self, update: PositionUpdate) -> Result<(), Box<dyn std::error::Error>> {
        let mut positions = self.positions.write().await;
        let key = (update.user_id, update.market.clone());
        
        let position = positions.entry(update.user_id).or_insert_with(|| Position {
            id: Uuid::new_v4(),
            user_id: update.user_id,
            market: update.market.clone(),
            side: if update.side == OrderSide::Buy { PositionSide::Long } else { PositionSide::Short },
            quantity: Decimal::ZERO,
            average_price: Decimal::ZERO,
            unrealized_pnl: Decimal::ZERO,
            realized_pnl: Decimal::ZERO,
            margin_used: Decimal::ZERO,
            leverage: Decimal::ONE,
            liquidation_price: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        });

        // Update position based on trade
        match (position.side.clone(), update.side) {
            (PositionSide::Long, OrderSide::Buy) => {
                // Adding to long position
                let total_value = position.quantity * position.average_price + update.quantity_change * update.price;
                position.quantity += update.quantity_change;
                position.average_price = total_value / position.quantity;
            },
            (PositionSide::Long, OrderSide::Sell) => {
                // Reducing long position
                if update.quantity_change >= position.quantity {
                    // Closing position
                    let realized_pnl = (update.price - position.average_price) * position.quantity;
                    position.realized_pnl += realized_pnl;
                    position.quantity = Decimal::ZERO;
                    position.average_price = Decimal::ZERO;
                } else {
                    // Partial reduction
                    let realized_pnl = (update.price - position.average_price) * update.quantity_change;
                    position.realized_pnl += realized_pnl;
                    position.quantity -= update.quantity_change;
                }
            },
            (PositionSide::Short, OrderSide::Sell) => {
                // Adding to short position
                let total_value = position.quantity * position.average_price + update.quantity_change * update.price;
                position.quantity += update.quantity_change;
                position.average_price = total_value / position.quantity;
            },
            (PositionSide::Short, OrderSide::Buy) => {
                // Reducing short position
                if update.quantity_change >= position.quantity {
                    // Closing position
                    let realized_pnl = (position.average_price - update.price) * position.quantity;
                    position.realized_pnl += realized_pnl;
                    position.quantity = Decimal::ZERO;
                    position.average_price = Decimal::ZERO;
                } else {
                    // Partial reduction
                    let realized_pnl = (position.average_price - update.price) * update.quantity_change;
                    position.realized_pnl += realized_pnl;
                    position.quantity -= update.quantity_change;
                }
            },
        }

        position.updated_at = Utc::now();

        // Update position risk
        self.update_position_risk(position).await?;

        // Save to database
        self.save_position(position).await?;

        info!("Position updated for user {} in market {}: quantity={}, avg_price={}", 
              update.user_id, update.market, position.quantity, position.average_price);

        Ok(())
    }

    /// Get user positions
    pub async fn get_user_positions(&self, user_id: Uuid) -> Result<Vec<Position>, Box<dyn std::error::Error>> {
        let positions = self.positions.read().await;
        let user_positions: Vec<Position> = positions
            .values()
            .filter(|p| p.user_id == user_id && p.quantity > Decimal::ZERO)
            .cloned()
            .collect();
        
        Ok(user_positions)
    }

    /// Get position by user and market
    pub async fn get_position(&self, user_id: Uuid, market: &str) -> Result<Option<Position>, Box<dyn std::error::Error>> {
        let positions = self.positions.read().await;
        let _key = (user_id, market.to_string());
        Ok(positions.get(&user_id).cloned())
    }

    /// Update market prices
    pub async fn update_market_price(&self, market: String, price: Decimal) -> Result<(), Box<dyn std::error::Error>> {
        let mut prices = self.market_prices.write().await;
        prices.insert(market.clone(), price);

        // Update unrealized PnL for all positions in this market
        let mut positions = self.positions.write().await;
        for position in positions.values_mut() {
            if position.market == market && position.quantity > Decimal::ZERO {
                self.calculate_unrealized_pnl(position, price).await;
            }
        }

        Ok(())
    }

    /// Calculate unrealized PnL
    async fn calculate_unrealized_pnl(&self, position: &mut Position, current_price: Decimal) {
        match position.side {
            PositionSide::Long => {
                position.unrealized_pnl = (current_price - position.average_price) * position.quantity;
            },
            PositionSide::Short => {
                position.unrealized_pnl = (position.average_price - current_price) * position.quantity;
            },
        }
    }

    /// Update position risk assessment
    async fn update_position_risk(&self, position: &Position) -> Result<(), Box<dyn std::error::Error>> {
        let mut risks = self.position_risks.write().await;
        
        let risk = PositionRisk {
            position_id: position.id,
            user_id: position.user_id,
            market: position.market.clone(),
            risk_score: self.calculate_risk_score(position).await,
            exposure: position.quantity * position.average_price,
            concentration_risk: self.calculate_concentration_risk(position).await,
            volatility_risk: self.calculate_volatility_risk(position).await,
            correlation_risk: self.calculate_correlation_risk(position).await,
            margin_ratio: self.calculate_margin_ratio(position).await,
            liquidation_risk: self.calculate_liquidation_risk(position).await,
            updated_at: Utc::now(),
        };

        risks.insert(position.id, risk);
        Ok(())
    }

    /// Calculate overall risk score
    async fn calculate_risk_score(&self, position: &Position) -> f64 {
        // Simplified risk scoring - in production, this would be more sophisticated
        let exposure_score = (position.quantity * position.average_price).to_f64().unwrap_or(0.0) / 10000.0;
        let leverage_score = position.leverage.to_f64().unwrap_or(1.0) * 0.5;
        let concentration_score = 0.3; // Placeholder
        let volatility_score = 0.2; // Placeholder
        
        (exposure_score + leverage_score + concentration_score + volatility_score).min(1.0)
    }

    /// Calculate concentration risk
    async fn calculate_concentration_risk(&self, _position: &Position) -> f64 {
        // Placeholder implementation
        0.3
    }

    /// Calculate volatility risk
    async fn calculate_volatility_risk(&self, _position: &Position) -> f64 {
        // Placeholder implementation
        0.2
    }

    /// Calculate correlation risk
    async fn calculate_correlation_risk(&self, _position: &Position) -> f64 {
        // Placeholder implementation
        0.1
    }

    /// Calculate margin ratio
    async fn calculate_margin_ratio(&self, position: &Position) -> f64 {
        if position.margin_used > Decimal::ZERO {
            (position.quantity * position.average_price / position.margin_used).to_f64().unwrap_or(0.0)
        } else {
            0.0
        }
    }

    /// Calculate liquidation risk
    async fn calculate_liquidation_risk(&self, _position: &Position) -> f64 {
        // Placeholder implementation
        0.1
    }

    /// Save position to database
    async fn save_position(&self, _position: &Position) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement database persistence
        Ok(())
    }

    /// Get position risk
    pub async fn get_position_risk(&self, position_id: Uuid) -> Result<Option<PositionRisk>, Box<dyn std::error::Error>> {
        let risks = self.position_risks.read().await;
        Ok(risks.get(&position_id).cloned())
    }

    /// Get all high-risk positions
    pub async fn get_high_risk_positions(&self, threshold: f64) -> Result<Vec<PositionRisk>, Box<dyn std::error::Error>> {
        let risks = self.position_risks.read().await;
        let high_risk: Vec<PositionRisk> = risks
            .values()
            .filter(|r| r.risk_score > threshold)
            .cloned()
            .collect();
        
        Ok(high_risk)
    }
}
