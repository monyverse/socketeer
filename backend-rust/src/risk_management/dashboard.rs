// Risk Management Dashboard - Real-time risk monitoring and management
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use tokio::sync::RwLock;
use rust_decimal::Decimal;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskMetrics {
    pub total_exposure: Decimal,
    pub max_drawdown: Decimal,
    pub var_95: Decimal, // Value at Risk 95%
    pub var_99: Decimal, // Value at Risk 99%
    pub sharpe_ratio: f64,
    pub volatility: f64,
    pub correlation_matrix: Vec<Vec<f64>>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionRisk {
    pub user_id: Uuid,
    pub market_id: String,
    pub position_size: Decimal,
    pub unrealized_pnl: Decimal,
    pub margin_used: Decimal,
    pub leverage: f64,
    pub liquidation_price: Option<Decimal>,
    pub risk_score: f64,
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAlert {
    pub id: Uuid,
    pub alert_type: RiskAlertType,
    pub severity: AlertSeverity,
    pub message: String,
    pub user_id: Option<Uuid>,
    pub market_id: Option<String>,
    pub threshold: Decimal,
    pub current_value: Decimal,
    pub created_at: DateTime<Utc>,
    pub acknowledged: bool,
    pub acknowledged_by: Option<Uuid>,
    pub acknowledged_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RiskAlertType {
    HighExposure,
    MarginCall,
    LiquidationRisk,
    VolatilitySpike,
    CorrelationBreakdown,
    UnusualActivity,
    SystemRisk,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskLimits {
    pub max_position_size: Decimal,
    pub max_leverage: f64,
    pub max_daily_loss: Decimal,
    pub max_drawdown: Decimal,
    pub min_margin_ratio: f64,
    pub max_correlation: f64,
}

pub struct RiskDashboard {
    metrics: Arc<RwLock<RiskMetrics>>,
    positions: Arc<RwLock<Vec<PositionRisk>>>,
    alerts: Arc<RwLock<Vec<RiskAlert>>>,
    limits: Arc<RwLock<RiskLimits>>,
}

impl RiskDashboard {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(RiskMetrics {
                total_exposure: Decimal::ZERO,
                max_drawdown: Decimal::ZERO,
                var_95: Decimal::ZERO,
                var_99: Decimal::ZERO,
                sharpe_ratio: 0.0,
                volatility: 0.0,
                correlation_matrix: vec![],
                timestamp: Utc::now(),
            })),
            positions: Arc::new(RwLock::new(vec![])),
            alerts: Arc::new(RwLock::new(vec![])),
            limits: Arc::new(RwLock::new(RiskLimits {
                max_position_size: Decimal::from(1000000), // 1M USD
                max_leverage: 100.0,
                max_daily_loss: Decimal::from(100000), // 100K USD
                max_drawdown: Decimal::from(500000), // 500K USD
                min_margin_ratio: 0.1, // 10%
                max_correlation: 0.8,
            })),
        }
    }

    pub async fn update_metrics(&self, new_metrics: RiskMetrics) {
        let mut metrics = self.metrics.write().await;
        *metrics = new_metrics;
    }

    pub async fn get_metrics(&self) -> RiskMetrics {
        self.metrics.read().await.clone()
    }

    pub async fn add_position(&self, position: PositionRisk) {
        let mut positions = self.positions.write().await;
        positions.push(position);
    }

    pub async fn get_positions(&self) -> Vec<PositionRisk> {
        self.positions.read().await.clone()
    }

    pub async fn get_high_risk_positions(&self) -> Vec<PositionRisk> {
        let positions = self.positions.read().await;
        positions
            .iter()
            .filter(|p| p.risk_score > 0.7)
            .cloned()
            .collect()
    }

    pub async fn add_alert(&self, alert: RiskAlert) {
        let mut alerts = self.alerts.write().await;
        alerts.push(alert);
    }

    pub async fn get_alerts(&self, unacknowledged_only: bool) -> Vec<RiskAlert> {
        let alerts = self.alerts.read().await;
        if unacknowledged_only {
            alerts.iter().filter(|a| !a.acknowledged).cloned().collect()
        } else {
            alerts.clone()
        }
    }

    pub async fn acknowledge_alert(&self, alert_id: Uuid, user_id: Uuid) -> Result<(), String> {
        let mut alerts = self.alerts.write().await;
        if let Some(alert) = alerts.iter_mut().find(|a| a.id == alert_id) {
            alert.acknowledged = true;
            alert.acknowledged_by = Some(user_id);
            alert.acknowledged_at = Some(Utc::now());
            Ok(())
        } else {
            Err("Alert not found".to_string())
        }
    }

    pub async fn update_limits(&self, new_limits: RiskLimits) {
        let mut limits = self.limits.write().await;
        *limits = new_limits;
    }

    pub async fn get_limits(&self) -> RiskLimits {
        self.limits.read().await.clone()
    }

    pub async fn calculate_portfolio_risk(&self) -> RiskMetrics {
        let positions = self.positions.read().await;
        let mut total_exposure = Decimal::ZERO;
        let mut total_pnl = Decimal::ZERO;

        for position in positions.iter() {
            total_exposure += position.position_size;
            total_pnl += position.unrealized_pnl;
        }

        // Calculate VaR (simplified)
        let var_95 = total_exposure * Decimal::from_f64(0.05).unwrap();
        let var_99 = total_exposure * Decimal::from_f64(0.01).unwrap();

        RiskMetrics {
            total_exposure,
            max_drawdown: total_pnl.min(Decimal::ZERO),
            var_95,
            var_99,
            sharpe_ratio: 0.0, // Would need historical data
            volatility: 0.0,   // Would need historical data
            correlation_matrix: vec![],
            timestamp: Utc::now(),
        }
    }

    pub async fn check_risk_limits(&self) -> Vec<RiskAlert> {
        let mut new_alerts = vec![];
        let limits = self.limits.read().await;
        let positions = self.positions.read().await;

        for position in positions.iter() {
            // Check leverage limits
            if position.leverage > limits.max_leverage {
                new_alerts.push(RiskAlert {
                    id: Uuid::new_v4(),
                    alert_type: RiskAlertType::HighExposure,
                    severity: AlertSeverity::High,
                    message: format!("User {} exceeded leverage limit", position.user_id),
                    user_id: Some(position.user_id),
                    market_id: Some(position.market_id.clone()),
                    threshold: Decimal::from_f64(limits.max_leverage).unwrap(),
                    current_value: Decimal::from_f64(position.leverage).unwrap(),
                    created_at: Utc::now(),
                    acknowledged: false,
                    acknowledged_by: None,
                    acknowledged_at: None,
                });
            }

            // Check margin ratio
            if position.margin_used > Decimal::ZERO {
                let margin_ratio = position.position_size / position.margin_used;
                if margin_ratio < Decimal::from_f64(limits.min_margin_ratio).unwrap() {
                    new_alerts.push(RiskAlert {
                        id: Uuid::new_v4(),
                        alert_type: RiskAlertType::MarginCall,
                        severity: AlertSeverity::Critical,
                        message: format!("User {} margin call", position.user_id),
                        user_id: Some(position.user_id),
                        market_id: Some(position.market_id.clone()),
                        threshold: Decimal::from_f64(limits.min_margin_ratio).unwrap(),
                        current_value: margin_ratio,
                        created_at: Utc::now(),
                        acknowledged: false,
                        acknowledged_by: None,
                        acknowledged_at: None,
                    });
                }
            }
        }

        new_alerts
    }
}
