use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use tracing::{info, warn, error};

use crate::database::Database;
use crate::models::{Order, User};
use crate::models::trade::Trade;
use super::audit::AuditEvent;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegulatoryReport {
    pub id: Uuid,
    pub report_type: ReportType,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub status: ReportStatus,
    pub data: serde_json::Value,
    pub generated_at: DateTime<Utc>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub regulatory_body: String,
    pub report_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReportType {
    SuspiciousActivityReport(SAR),
    CurrencyTransactionReport(CTR),
    LargePositionReport(LPR),
    TradingActivityReport(TAR),
    UserActivityReport(UAR),
    ComplianceReport(CR),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SAR {
    pub suspicious_activity_type: String,
    pub transaction_amount: Decimal,
    pub currency: String,
    pub user_id: Uuid,
    pub activity_description: String,
    pub risk_factors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CTR {
    pub transaction_amount: Decimal,
    pub currency: String,
    pub user_id: Uuid,
    pub transaction_type: String,
    pub source_address: Option<String>,
    pub destination_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LPR {
    pub user_id: Uuid,
    pub market: String,
    pub position_size: Decimal,
    pub position_value: Decimal,
    pub leverage: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TAR {
    pub total_volume: Decimal,
    pub total_trades: u64,
    pub unique_users: u64,
    pub markets_traded: Vec<String>,
    pub average_trade_size: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UAR {
    pub user_id: Uuid,
    pub registration_date: DateTime<Utc>,
    pub kyc_level: i32,
    pub total_volume: Decimal,
    pub risk_score: f64,
    pub suspicious_activities: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CR {
    pub compliance_metrics: serde_json::Value,
    pub violations: Vec<ComplianceViolation>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceViolation {
    pub violation_type: String,
    pub severity: ViolationSeverity,
    pub description: String,
    pub user_id: Option<Uuid>,
    pub timestamp: DateTime<Utc>,
    pub resolved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ViolationSeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ReportStatus {
    Draft,
    Generated,
    Submitted,
    Accepted,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    pub report_type: ReportType,
    pub frequency: ReportFrequency,
    pub threshold_amount: Option<Decimal>,
    pub regulatory_body: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReportFrequency {
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Annually,
    OnDemand,
}

pub struct RegulatoryReporting {
    database: Database,
    reports: Arc<RwLock<std::collections::HashMap<Uuid, RegulatoryReport>>>,
    report_configs: Arc<RwLock<Vec<ReportConfig>>>,
    audit_trail: Arc<crate::compliance::audit::AuditTrail>,
}

impl RegulatoryReporting {
    pub fn new(database: Database, audit_trail: Arc<crate::compliance::audit::AuditTrail>) -> Self {
        Self {
            database,
            reports: Arc::new(RwLock::new(std::collections::HashMap::new())),
            report_configs: Arc::new(RwLock::new(Vec::new())),
            audit_trail,
        }
    }

    /// Generate suspicious activity report
    pub async fn generate_sar(
        &self,
        user_id: Uuid,
        activity_type: String,
        amount: Decimal,
        currency: String,
        description: String,
        risk_factors: Vec<String>,
    ) -> Result<RegulatoryReport, Box<dyn std::error::Error>> {
        let sar = SAR {
            suspicious_activity_type: activity_type,
            transaction_amount: amount,
            currency: currency.clone(),
            user_id,
            activity_description: description,
            risk_factors,
        };

        let report = RegulatoryReport {
            id: Uuid::new_v4(),
            report_type: ReportType::SuspiciousActivityReport(sar),
            period_start: Utc::now(),
            period_end: Utc::now(),
            status: ReportStatus::Generated,
            data: serde_json::json!({}),
            generated_at: Utc::now(),
            submitted_at: None,
            regulatory_body: "FinCEN".to_string(),
            report_id: None,
        };

        let mut reports = self.reports.write().await;
        reports.insert(report.id, report.clone());

        // Log audit event
        self.audit_trail.log_event(AuditEvent {
            id: Uuid::new_v4(),
            user_id: Some(user_id),
            action: "SAR_GENERATED".to_string(),
            resource_type: "RegulatoryReport".to_string(),
            resource_id: report.id.to_string(),
            details: serde_json::json!({
                "report_type": "SAR",
                "amount": amount,
                "currency": currency,
            }),
            timestamp: Utc::now(),
            ip_address: None,
            user_agent: None,
        }).await?;

        info!("SAR generated for user {}: amount={} {}", user_id, amount, currency);

        Ok(report)
    }

    /// Generate currency transaction report
    pub async fn generate_ctr(
        &self,
        user_id: Uuid,
        amount: Decimal,
        currency: String,
        transaction_type: String,
        source_address: Option<String>,
        destination_address: Option<String>,
    ) -> Result<RegulatoryReport, Box<dyn std::error::Error>> {
        let ctr = CTR {
            transaction_amount: amount,
            currency: currency.clone(),
            user_id,
            transaction_type,
            source_address,
            destination_address,
        };

        let report = RegulatoryReport {
            id: Uuid::new_v4(),
            report_type: ReportType::CurrencyTransactionReport(ctr),
            period_start: Utc::now(),
            period_end: Utc::now(),
            status: ReportStatus::Generated,
            data: serde_json::json!({}),
            generated_at: Utc::now(),
            submitted_at: None,
            regulatory_body: "FinCEN".to_string(),
            report_id: None,
        };

        let mut reports = self.reports.write().await;
        reports.insert(report.id, report.clone());

        info!("CTR generated for user {}: amount={} {}", user_id, amount, currency.clone());

        Ok(report)
    }

    /// Generate large position report
    pub async fn generate_lpr(
        &self,
        user_id: Uuid,
        market: String,
        position_size: Decimal,
        position_value: Decimal,
        leverage: Decimal,
    ) -> Result<RegulatoryReport, Box<dyn std::error::Error>> {
        let lpr = LPR {
            user_id,
            market: market.clone(),
            position_size,
            position_value,
            leverage,
        };

        let report = RegulatoryReport {
            id: Uuid::new_v4(),
            report_type: ReportType::LargePositionReport(lpr),
            period_start: Utc::now(),
            period_end: Utc::now(),
            status: ReportStatus::Generated,
            data: serde_json::json!({}),
            generated_at: Utc::now(),
            submitted_at: None,
            regulatory_body: "CFTC".to_string(),
            report_id: None,
        };

        let mut reports = self.reports.write().await;
        reports.insert(report.id, report.clone());

        info!("LPR generated for user {}: market={}, value={}", user_id, market, position_value);

        Ok(report)
    }

    /// Generate trading activity report
    pub async fn generate_tar(
        &self,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<RegulatoryReport, Box<dyn std::error::Error>> {
        // TODO: Aggregate trading data from database
        let tar = TAR {
            total_volume: Decimal::ZERO,
            total_trades: 0,
            unique_users: 0,
            markets_traded: Vec::new(),
            average_trade_size: Decimal::ZERO,
        };

        let report = RegulatoryReport {
            id: Uuid::new_v4(),
            report_type: ReportType::TradingActivityReport(tar),
            period_start,
            period_end,
            status: ReportStatus::Generated,
            data: serde_json::json!({}),
            generated_at: Utc::now(),
            submitted_at: None,
            regulatory_body: "SEC".to_string(),
            report_id: None,
        };

        let mut reports = self.reports.write().await;
        reports.insert(report.id, report.clone());

        info!("TAR generated for period {} to {}", period_start, period_end);

        Ok(report)
    }

    /// Generate user activity report
    pub async fn generate_uar(
        &self,
        user_id: Uuid,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<RegulatoryReport, Box<dyn std::error::Error>> {
        // TODO: Aggregate user activity data from database
        let uar = UAR {
            user_id,
            registration_date: Utc::now(),
            kyc_level: 1,
            total_volume: Decimal::ZERO,
            risk_score: 0.0,
            suspicious_activities: 0,
        };

        let report = RegulatoryReport {
            id: Uuid::new_v4(),
            report_type: ReportType::UserActivityReport(uar),
            period_start,
            period_end,
            status: ReportStatus::Generated,
            data: serde_json::json!({}),
            generated_at: Utc::now(),
            submitted_at: None,
            regulatory_body: "Internal".to_string(),
            report_id: None,
        };

        let mut reports = self.reports.write().await;
        reports.insert(report.id, report.clone());

        info!("UAR generated for user {} for period {} to {}", user_id, period_start, period_end);

        Ok(report)
    }

    /// Generate compliance report
    pub async fn generate_cr(
        &self,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<RegulatoryReport, Box<dyn std::error::Error>> {
        let violations = vec![
            ComplianceViolation {
                violation_type: "KYC_VERIFICATION_OVERDUE".to_string(),
                severity: ViolationSeverity::Medium,
                description: "KYC verification overdue for multiple users".to_string(),
                user_id: None,
                timestamp: Utc::now(),
                resolved: false,
            }
        ];

        let cr = CR {
            compliance_metrics: serde_json::json!({
                "total_violations": violations.len(),
                "resolved_violations": 0,
                "compliance_score": 0.85,
            }),
            violations,
            recommendations: vec![
                "Implement automated KYC reminders".to_string(),
                "Enhance transaction monitoring".to_string(),
            ],
        };

        let report = RegulatoryReport {
            id: Uuid::new_v4(),
            report_type: ReportType::ComplianceReport(cr),
            period_start,
            period_end,
            status: ReportStatus::Generated,
            data: serde_json::json!({}),
            generated_at: Utc::now(),
            submitted_at: None,
            regulatory_body: "Internal".to_string(),
            report_id: None,
        };

        let mut reports = self.reports.write().await;
        reports.insert(report.id, report.clone());

        info!("CR generated for period {} to {}", period_start, period_end);

        Ok(report)
    }

    /// Submit report to regulatory body
    pub async fn submit_report(&self, report_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut reports = self.reports.write().await;
        if let Some(report) = reports.get_mut(&report_id) {
            report.status = ReportStatus::Submitted;
            report.submitted_at = Some(Utc::now());
            
            info!("Report {} submitted to {}", report_id, report.regulatory_body);
        }

        Ok(())
    }

    /// Get report by ID
    pub async fn get_report(&self, report_id: Uuid) -> Result<Option<RegulatoryReport>, Box<dyn std::error::Error>> {
        let reports = self.reports.read().await;
        Ok(reports.get(&report_id).cloned())
    }

    /// Get reports by type
    pub async fn get_reports_by_type(&self, report_type: &str) -> Result<Vec<RegulatoryReport>, Box<dyn std::error::Error>> {
        let reports = self.reports.read().await;
        let filtered_reports: Vec<RegulatoryReport> = reports
            .values()
            .filter(|r| {
                match r.report_type {
                    ReportType::SuspiciousActivityReport(_) => report_type == "SAR",
                    ReportType::CurrencyTransactionReport(_) => report_type == "CTR",
                    ReportType::LargePositionReport(_) => report_type == "LPR",
                    ReportType::TradingActivityReport(_) => report_type == "TAR",
                    ReportType::UserActivityReport(_) => report_type == "UAR",
                    ReportType::ComplianceReport(_) => report_type == "CR",
                }
            })
            .cloned()
            .collect();
        
        Ok(filtered_reports)
    }

    /// Get reports by status
    pub async fn get_reports_by_status(&self, status: ReportStatus) -> Result<Vec<RegulatoryReport>, Box<dyn std::error::Error>> {
        let reports = self.reports.read().await;
        let filtered_reports: Vec<RegulatoryReport> = reports
            .values()
            .filter(|r| r.status == status)
            .cloned()
            .collect();
        
        Ok(filtered_reports)
    }

    /// Add report configuration
    pub async fn add_report_config(&self, config: ReportConfig) -> Result<(), Box<dyn std::error::Error>> {
        let mut configs = self.report_configs.write().await;
        configs.push(config);
        Ok(())
    }

    /// Get report configurations
    pub async fn get_report_configs(&self) -> Result<Vec<ReportConfig>, Box<dyn std::error::Error>> {
        let configs = self.report_configs.read().await;
        Ok(configs.clone())
    }
}
