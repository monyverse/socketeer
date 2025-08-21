pub mod position;
pub mod margin;
pub mod limits;
pub mod alerts;
pub mod dashboard;

pub use position::PositionMonitor;
pub use margin::MarginManager;
pub use limits::RiskLimits;
pub use alerts::RiskAlerts;
pub use dashboard::RiskDashboard;

// RiskManager struct
pub struct RiskManager {
    position_monitor: PositionMonitor,
    margin_manager: MarginManager,
    risk_limits: RiskLimits,
    risk_alerts: RiskAlerts,
}

impl RiskManager {
    pub fn new(database: crate::database::Database) -> Self {
        Self {
            position_monitor: PositionMonitor::new(database.clone()),
            margin_manager: MarginManager::new(database.clone()),
            risk_limits: RiskLimits::new(database.clone()),
            risk_alerts: RiskAlerts::new(database),
        }
    }
}
