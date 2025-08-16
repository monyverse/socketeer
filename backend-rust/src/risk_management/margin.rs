use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::{ToPrimitive, FromPrimitive};
use tracing::{info, warn, error};

use crate::models::Account;
use crate::database::Database;
use super::position::Position;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginAccount {
    pub id: Uuid,
    pub user_id: Uuid,
    pub currency: String,
    pub balance: Decimal,
    pub available_margin: Decimal,
    pub used_margin: Decimal,
    pub free_margin: Decimal,
    pub margin_level: f64,
    pub margin_ratio: f64,
    pub maintenance_margin: Decimal,
    pub initial_margin: Decimal,
    pub leverage: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCall {
    pub id: Uuid,
    pub user_id: Uuid,
    pub account_id: Uuid,
    pub margin_level: f64,
    pub required_margin: Decimal,
    pub current_margin: Decimal,
    pub deficit: Decimal,
    pub status: MarginCallStatus,
    pub created_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MarginCallStatus {
    Active,
    Resolved,
    Liquidated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCalculation {
    pub user_id: Uuid,
    pub total_equity: Decimal,
    pub total_margin_used: Decimal,
    pub available_margin: Decimal,
    pub margin_level: f64,
    pub margin_ratio: f64,
    pub maintenance_margin: Decimal,
    pub initial_margin: Decimal,
    pub free_margin: Decimal,
    pub positions: Vec<Position>,
}

pub struct MarginManager {
    database: Database,
    margin_accounts: Arc<RwLock<std::collections::HashMap<Uuid, MarginAccount>>>,
    margin_calls: Arc<RwLock<std::collections::HashMap<Uuid, MarginCall>>>,
    margin_requirements: Arc<RwLock<std::collections::HashMap<String, MarginRequirements>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginRequirements {
    pub market: String,
    pub initial_margin_rate: f64,
    pub maintenance_margin_rate: f64,
    pub max_leverage: Decimal,
    pub margin_call_threshold: f64,
    pub liquidation_threshold: f64,
}

impl MarginManager {
    pub fn new(database: Database) -> Self {
        Self {
            database,
            margin_accounts: Arc::new(RwLock::new(std::collections::HashMap::new())),
            margin_calls: Arc::new(RwLock::new(std::collections::HashMap::new())),
            margin_requirements: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Calculate margin requirements for a position
    pub async fn calculate_margin_requirements(
        &self,
        user_id: Uuid,
        market: &str,
        quantity: Decimal,
        price: Decimal,
        leverage: Decimal,
    ) -> Result<Decimal, Box<dyn std::error::Error>> {
        let requirements = self.get_margin_requirements(market).await;
        let position_value = quantity * price;
        let required_margin = position_value / leverage * Decimal::from_f64(requirements.initial_margin_rate).unwrap_or(Decimal::ZERO);
        
        Ok(required_margin)
    }

    /// Update margin account
    pub async fn update_margin_account(
        &self,
        user_id: Uuid,
        currency: &str,
        balance_change: Decimal,
        margin_used_change: Decimal,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut accounts = self.margin_accounts.write().await;
        let _key = (user_id, currency.to_string());
        
        let account = accounts.entry(user_id).or_insert_with(|| MarginAccount {
            id: Uuid::new_v4(),
            user_id,
            currency: currency.to_string(),
            balance: Decimal::ZERO,
            available_margin: Decimal::ZERO,
            used_margin: Decimal::ZERO,
            free_margin: Decimal::ZERO,
            margin_level: 0.0,
            margin_ratio: 0.0,
            maintenance_margin: Decimal::ZERO,
            initial_margin: Decimal::ZERO,
            leverage: Decimal::ONE,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        });

        account.balance += balance_change;
        account.used_margin += margin_used_change;
        account.available_margin = account.balance - account.used_margin;
        account.free_margin = account.available_margin;
        account.updated_at = Utc::now();

        // Recalculate margin metrics
        self.recalculate_margin_metrics(account).await?;

        // Check for margin calls
        self.check_margin_call(account).await?;

        info!("Margin account updated for user {}: balance={}, used_margin={}, margin_level={}", 
              user_id, account.balance, account.used_margin, account.margin_level);

        Ok(())
    }

    /// Calculate comprehensive margin calculation
    pub async fn calculate_margin(
        &self,
        user_id: Uuid,
        positions: Vec<Position>,
    ) -> Result<MarginCalculation, Box<dyn std::error::Error>> {
        let mut total_equity = Decimal::ZERO;
        let mut total_margin_used = Decimal::ZERO;
        let mut total_maintenance_margin = Decimal::ZERO;
        let mut total_initial_margin = Decimal::ZERO;

        // Calculate margin for each position
        for position in &positions {
            let position_value = position.quantity * position.average_price;
            let requirements = self.get_margin_requirements(&position.market).await;
            
                    let initial_margin = position_value / position.leverage * Decimal::from_f64(requirements.initial_margin_rate).unwrap_or(Decimal::ZERO);
        let maintenance_margin = position_value / position.leverage * Decimal::from_f64(requirements.maintenance_margin_rate).unwrap_or(Decimal::ZERO);
            
            total_equity += position.unrealized_pnl;
            total_margin_used += initial_margin;
            total_maintenance_margin += maintenance_margin;
            total_initial_margin += initial_margin;
        }

        let available_margin = total_equity;
        let free_margin = available_margin - total_margin_used;
        let margin_level = if total_margin_used > Decimal::ZERO {
            (available_margin / total_margin_used).to_f64().unwrap_or(0.0)
        } else {
            0.0
        };
        let margin_ratio = if total_maintenance_margin > Decimal::ZERO {
            (available_margin / total_maintenance_margin).to_f64().unwrap_or(0.0)
        } else {
            0.0
        };

        Ok(MarginCalculation {
            user_id,
            total_equity,
            total_margin_used,
            available_margin,
            margin_level,
            margin_ratio,
            maintenance_margin: total_maintenance_margin,
            initial_margin: total_initial_margin,
            free_margin,
            positions,
        })
    }

    /// Check for margin calls
    async fn check_margin_call(&self, account: &MarginAccount) -> Result<(), Box<dyn std::error::Error>> {
        let mut margin_calls = self.margin_calls.write().await;
        
        // Check if margin level is below threshold
        if account.margin_level < 1.2 { // 120% margin level threshold
            let existing_call = margin_calls.values().find(|call| 
                call.user_id == account.user_id && call.status == MarginCallStatus::Active
            );

            if existing_call.is_none() {
                let margin_call = MarginCall {
                    id: Uuid::new_v4(),
                    user_id: account.user_id,
                    account_id: account.id,
                    margin_level: account.margin_level,
                    required_margin: account.maintenance_margin,
                    current_margin: account.available_margin,
                    deficit: account.maintenance_margin - account.available_margin,
                    status: MarginCallStatus::Active,
                    created_at: Utc::now(),
                    resolved_at: None,
                };

                margin_calls.insert(margin_call.id, margin_call.clone());
                
                warn!("Margin call issued for user {}: margin_level={}, deficit={}", 
                      account.user_id, account.margin_level, margin_call.deficit);
            }
        } else {
            // Resolve existing margin calls if margin level is now sufficient
            for call in margin_calls.values_mut() {
                if call.user_id == account.user_id && call.status == MarginCallStatus::Active {
                    call.status = MarginCallStatus::Resolved;
                    call.resolved_at = Some(Utc::now());
                    
                    info!("Margin call resolved for user {}: margin_level={}", 
                          account.user_id, account.margin_level);
                }
            }
        }

        Ok(())
    }

    /// Recalculate margin metrics
    async fn recalculate_margin_metrics(&self, account: &mut MarginAccount) -> Result<(), Box<dyn std::error::Error>> {
        if account.used_margin > Decimal::ZERO {
            account.margin_level = (account.available_margin / account.used_margin).to_f64().unwrap_or(0.0);
            account.margin_ratio = (account.available_margin / account.maintenance_margin).to_f64().unwrap_or(0.0);
        } else {
            account.margin_level = 0.0;
            account.margin_ratio = 0.0;
        }

        Ok(())
    }

    /// Get margin requirements for a market
    async fn get_margin_requirements(&self, market: &str) -> MarginRequirements {
        let requirements = self.margin_requirements.read().await;
        requirements.get(market).cloned().unwrap_or_else(|| MarginRequirements {
            market: market.to_string(),
            initial_margin_rate: 0.1, // 10% initial margin
            maintenance_margin_rate: 0.05, // 5% maintenance margin
            max_leverage: Decimal::from(10), // 10x leverage
            margin_call_threshold: 1.2, // 120% margin level
            liquidation_threshold: 1.0, // 100% margin level
        })
    }

    /// Get margin account
    pub async fn get_margin_account(&self, user_id: Uuid, currency: &str) -> Result<Option<MarginAccount>, Box<dyn std::error::Error>> {
        let accounts = self.margin_accounts.read().await;
        // Find account by user_id and currency
        let account = accounts.values().find(|account| account.user_id == user_id && account.currency == currency);
        Ok(account.cloned())
    }

    /// Get active margin calls for a user
    pub async fn get_active_margin_calls(&self, user_id: Uuid) -> Result<Vec<MarginCall>, Box<dyn std::error::Error>> {
        let margin_calls = self.margin_calls.read().await;
        let active_calls: Vec<MarginCall> = margin_calls
            .values()
            .filter(|call| call.user_id == user_id && call.status == MarginCallStatus::Active)
            .cloned()
            .collect();
        
        Ok(active_calls)
    }

    /// Get all active margin calls
    pub async fn get_all_active_margin_calls(&self) -> Result<Vec<MarginCall>, Box<dyn std::error::Error>> {
        let margin_calls = self.margin_calls.read().await;
        let active_calls: Vec<MarginCall> = margin_calls
            .values()
            .filter(|call| call.status == MarginCallStatus::Active)
            .cloned()
            .collect();
        
        Ok(active_calls)
    }

    /// Set margin requirements for a market
    pub async fn set_margin_requirements(&self, requirements: MarginRequirements) -> Result<(), Box<dyn std::error::Error>> {
        let mut reqs = self.margin_requirements.write().await;
        reqs.insert(requirements.market.clone(), requirements);
        Ok(())
    }

    /// Liquidate positions for margin call
    pub async fn liquidate_positions(&self, user_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement position liquidation logic
        warn!("Liquidating positions for user {}", user_id);
        Ok(())
    }
}
