use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use tracing::{info, warn, error};

use crate::database::Database;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskLimit {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub limit_type: RiskLimitType,
    pub value: Decimal,
    pub currency: String,
    pub period: LimitPeriod,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RiskLimitType {
    PositionSize,
    DailyLoss,
    DailyVolume,
    Leverage,
    Concentration,
    Drawdown,
    Exposure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LimitPeriod {
    PerTrade,
    Daily,
    Weekly,
    Monthly,
    Continuous,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitViolation {
    pub id: Uuid,
    pub user_id: Uuid,
    pub limit_id: Uuid,
    pub limit_type: RiskLimitType,
    pub current_value: Decimal,
    pub limit_value: Decimal,
    pub violation_amount: Decimal,
    pub timestamp: DateTime<Utc>,
    pub resolved: bool,
}

pub struct RiskLimits {
    database: Database,
    limits: Arc<RwLock<std::collections::HashMap<Uuid, RiskLimit>>>,
    violations: Arc<RwLock<std::collections::HashMap<Uuid, LimitViolation>>>,
}

impl RiskLimits {
    pub fn new(database: Database) -> Self {
        Self {
            database,
            limits: Arc::new(RwLock::new(std::collections::HashMap::new())),
            violations: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Add a risk limit
    pub async fn add_limit(&self, limit: RiskLimit) -> Result<(), Box<dyn std::error::Error>> {
        let mut limits = self.limits.write().await;
        limits.insert(limit.id, limit.clone());
        
        info!("Added risk limit: {:?} for user {:?}", limit.limit_type, limit.user_id);
        Ok(())
    }

    /// Check if a value exceeds the limit
    pub async fn check_limit(
        &self,
        user_id: Uuid,
        limit_type: RiskLimitType,
        value: Decimal,
        currency: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let limits = self.limits.read().await;
        
        // Find applicable limits
        let applicable_limits: Vec<&RiskLimit> = limits
            .values()
            .filter(|limit| {
                limit.enabled &&
                limit.limit_type == limit_type &&
                limit.currency == currency &&
                (limit.user_id.is_none() || limit.user_id == Some(user_id))
            })
            .collect();

        for limit in applicable_limits {
            if value > limit.value {
                // Create violation record
                let violation = LimitViolation {
                    id: Uuid::new_v4(),
                    user_id,
                    limit_id: limit.id,
                    limit_type: limit.limit_type.clone(),
                    current_value: value,
                    limit_value: limit.value,
                    violation_amount: value - limit.value,
                    timestamp: Utc::now(),
                    resolved: false,
                };

                let mut violations = self.violations.write().await;
                violations.insert(violation.id, violation.clone());

                warn!("Risk limit violation: user={}, type={:?}, value={}, limit={}", 
                      user_id, limit_type, value, limit.value);

                return Ok(true); // Limit exceeded
            }
        }

        Ok(false) // Within limits
    }

    /// Get user limits
    pub async fn get_user_limits(&self, user_id: Uuid) -> Result<Vec<RiskLimit>, Box<dyn std::error::Error>> {
        let limits = self.limits.read().await;
        let user_limits: Vec<RiskLimit> = limits
            .values()
            .filter(|limit| limit.user_id == Some(user_id) || limit.user_id.is_none())
            .cloned()
            .collect();
        
        Ok(user_limits)
    }

    /// Get limit violations for a user
    pub async fn get_user_violations(&self, user_id: Uuid) -> Result<Vec<LimitViolation>, Box<dyn std::error::Error>> {
        let violations = self.violations.read().await;
        let user_violations: Vec<LimitViolation> = violations
            .values()
            .filter(|violation| violation.user_id == user_id)
            .cloned()
            .collect();
        
        Ok(user_violations)
    }

    /// Resolve a violation
    pub async fn resolve_violation(&self, violation_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut violations = self.violations.write().await;
        if let Some(violation) = violations.get_mut(&violation_id) {
            violation.resolved = true;
            info!("Resolved violation: {}", violation_id);
        }
        Ok(())
    }
}
