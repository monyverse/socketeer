pub mod reporting;
pub mod monitoring;
pub mod audit;
pub mod dashboard;

pub use audit::AuditTrail;
pub use reporting::RegulatoryReporting;
pub use dashboard::ComplianceDashboard;

// ComplianceManager struct
pub struct ComplianceManager {
    audit_trail: Option<AuditTrail>,
    regulatory_reporting: Option<RegulatoryReporting>,
    compliance_dashboard: ComplianceDashboard,
}

impl ComplianceManager {
    pub fn new() -> Self {
        Self {
            audit_trail: None,
            regulatory_reporting: None,
            compliance_dashboard: ComplianceDashboard::new(),
        }
    }
}
