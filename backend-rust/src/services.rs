use std::sync::Arc;
use crate::database::Database;
use crate::config::Config;
use crate::monitoring::Metrics;
use crate::trading::TradingService;
use crate::blockchain::BlockchainService;
use crate::notifications::NotificationService;

// Phase 3E: Integration and Enhancement services
use crate::auth_client::AuthClient;
use crate::risk_management::{PositionMonitor, MarginManager, RiskLimits, RiskAlerts};
use crate::compliance::{RegulatoryReporting, AuditTrail};

pub struct Services {
    pub database: Database,
    pub trading_service: TradingService,
    pub blockchain_service: BlockchainService,
    pub notification_service: NotificationService,
    
    // Phase 3E: Integration and Enhancement services
    pub auth_client: Arc<AuthClient>,
    pub position_monitor: Arc<PositionMonitor>,
    pub margin_manager: Arc<MarginManager>,
    pub risk_limits: Arc<RiskLimits>,
    pub risk_alerts: Arc<RiskAlerts>,
    pub regulatory_reporting: Arc<RegulatoryReporting>,
    pub audit_trail: Arc<AuditTrail>,
}

impl Services {
    pub async fn new(
        database: Database,
        config: Config,
        metrics: Arc<Metrics>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let trading_service = TradingService::new(
            database.clone(),
            config.trading.clone(),
            metrics.clone(),
        ).await?;

        let blockchain_service = BlockchainService::new(
            config.clone(),
            metrics.clone(),
        );

        let notification_service = NotificationService::new(
            config.clone(),
            metrics.clone(),
        );

        // Initialize Phase 3E services
        let auth_client = Arc::new(AuthClient::new(&config)?);
        let audit_trail = Arc::new(AuditTrail::new(database.clone()));
        let position_monitor = Arc::new(PositionMonitor::new(database.clone()));
        let margin_manager = Arc::new(MarginManager::new(database.clone()));
        let risk_limits = Arc::new(RiskLimits::new(database.clone()));
        let risk_alerts = Arc::new(RiskAlerts::new(database.clone()));
        let regulatory_reporting = Arc::new(RegulatoryReporting::new(database.clone(), audit_trail.clone()));

        Ok(Self {
            database,
            trading_service,
            blockchain_service,
            notification_service,
            
            // Phase 3E: Integration and Enhancement services
            auth_client,
            position_monitor,
            margin_manager,
            risk_limits,
            risk_alerts,
            regulatory_reporting,
            audit_trail,
        })
    }
}
