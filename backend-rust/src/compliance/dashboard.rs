// Compliance Dashboard - KYC, AML, and regulatory monitoring
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use tokio::sync::RwLock;
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceMetrics {
    pub total_users: u64,
    pub pending_kyc: u64,
    pub approved_kyc: u64,
    pub rejected_kyc: u64,
    pub suspicious_transactions: u64,
    pub frozen_accounts: u64,
    pub daily_registrations: u64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KYCApplication {
    pub id: Uuid,
    pub user_id: Uuid,
    pub status: KYCStatus,
    pub level: KYCLevel,
    pub documents: Vec<Document>,
    pub personal_info: PersonalInfo,
    pub submitted_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub reviewed_by: Option<Uuid>,
    pub rejection_reason: Option<String>,
    pub notes: Vec<ComplianceNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum KYCStatus {
    Pending,
    UnderReview,
    Approved,
    Rejected,
    Suspended,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KYCLevel {
    Level1, // Basic verification
    Level2, // Enhanced verification
    Level3, // Full verification
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: Uuid,
    pub document_type: DocumentType,
    pub file_path: String,
    pub file_hash: String,
    pub uploaded_at: DateTime<Utc>,
    pub verified: bool,
    pub verification_date: Option<DateTime<Utc>>,
    pub verification_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DocumentType {
    Passport,
    NationalId,
    DriversLicense,
    UtilityBill,
    BankStatement,
    ProofOfAddress,
    Selfie,
    VideoVerification,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalInfo {
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: DateTime<Utc>,
    pub nationality: String,
    pub country_of_residence: String,
    pub address: Address,
    pub phone: String,
    pub email: String,
    pub occupation: Option<String>,
    pub source_of_funds: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub street: String,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: String,
    pub country: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceNote {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub is_internal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuspiciousActivity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub activity_type: ActivityType,
    pub risk_score: f64,
    pub description: String,
    pub amount: Option<Decimal>,
    pub currency: Option<String>,
    pub detected_at: DateTime<Utc>,
    pub status: AlertStatus,
    pub assigned_to: Option<Uuid>,
    pub investigation_notes: Vec<ComplianceNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActivityType {
    LargeTransaction,
    UnusualPattern,
    HighRiskCountry,
    SanctionedEntity,
    MultipleAccounts,
    RapidTransactions,
    Structuring,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertStatus {
    New,
    UnderInvestigation,
    FalsePositive,
    Confirmed,
    Resolved,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRule {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub rule_type: RuleType,
    pub conditions: Vec<RuleCondition>,
    pub actions: Vec<RuleAction>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleType {
    TransactionLimit,
    GeographicRestriction,
    SanctionCheck,
    RiskScoring,
    BehavioralAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleCondition {
    pub field: String,
    pub operator: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleAction {
    Block,
    Flag,
    RequireApproval,
    SendAlert,
    FreezeAccount,
}

pub struct ComplianceDashboard {
    metrics: Arc<RwLock<ComplianceMetrics>>,
    kyc_applications: Arc<RwLock<Vec<KYCApplication>>>,
    suspicious_activities: Arc<RwLock<Vec<SuspiciousActivity>>>,
    compliance_rules: Arc<RwLock<Vec<ComplianceRule>>>,
}

impl ComplianceDashboard {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(ComplianceMetrics {
                total_users: 0,
                pending_kyc: 0,
                approved_kyc: 0,
                rejected_kyc: 0,
                suspicious_transactions: 0,
                frozen_accounts: 0,
                daily_registrations: 0,
                timestamp: Utc::now(),
            })),
            kyc_applications: Arc::new(RwLock::new(vec![])),
            suspicious_activities: Arc::new(RwLock::new(vec![])),
            compliance_rules: Arc::new(RwLock::new(vec![])),
        }
    }

    pub async fn update_metrics(&self, new_metrics: ComplianceMetrics) {
        let mut metrics = self.metrics.write().await;
        *metrics = new_metrics;
    }

    pub async fn get_metrics(&self) -> ComplianceMetrics {
        self.metrics.read().await.clone()
    }

    pub async fn add_kyc_application(&self, application: KYCApplication) {
        let mut applications = self.kyc_applications.write().await;
        applications.push(application);
    }

    pub async fn get_kyc_applications(&self, status: Option<KYCStatus>) -> Vec<KYCApplication> {
        let applications = self.kyc_applications.read().await;
        if let Some(status_filter) = status {
            applications
                .iter()
                .filter(|app| app.status == status_filter)
                .cloned()
                .collect()
        } else {
            applications.clone()
        }
    }

    pub async fn update_kyc_status(
        &self,
        application_id: Uuid,
        status: KYCStatus,
        reviewer_id: Uuid,
        rejection_reason: Option<String>,
    ) -> Result<(), String> {
        let mut applications = self.kyc_applications.write().await;
        if let Some(application) = applications.iter_mut().find(|app| app.id == application_id) {
            application.status = status;
            application.reviewed_at = Some(Utc::now());
            application.reviewed_by = Some(reviewer_id);
            application.rejection_reason = rejection_reason;
            Ok(())
        } else {
            Err("KYC application not found".to_string())
        }
    }

    pub async fn add_compliance_note(
        &self,
        application_id: Uuid,
        note: ComplianceNote,
    ) -> Result<(), String> {
        let mut applications = self.kyc_applications.write().await;
        if let Some(application) = applications.iter_mut().find(|app| app.id == application_id) {
            application.notes.push(note);
            Ok(())
        } else {
            Err("KYC application not found".to_string())
        }
    }

    pub async fn add_suspicious_activity(&self, activity: SuspiciousActivity) {
        let mut activities = self.suspicious_activities.write().await;
        activities.push(activity);
    }

    pub async fn get_suspicious_activities(&self, status: Option<AlertStatus>) -> Vec<SuspiciousActivity> {
        let activities = self.suspicious_activities.read().await;
        if let Some(status_filter) = status {
            activities
                .iter()
                .filter(|activity| activity.status == status_filter)
                .cloned()
                .collect()
        } else {
            activities.clone()
        }
    }

    pub async fn update_activity_status(
        &self,
        activity_id: Uuid,
        status: AlertStatus,
        assigned_to: Option<Uuid>,
    ) -> Result<(), String> {
        let mut activities = self.suspicious_activities.write().await;
        if let Some(activity) = activities.iter_mut().find(|a| a.id == activity_id) {
            activity.status = status;
            activity.assigned_to = assigned_to;
            Ok(())
        } else {
            Err("Suspicious activity not found".to_string())
        }
    }

    pub async fn add_investigation_note(
        &self,
        activity_id: Uuid,
        note: ComplianceNote,
    ) -> Result<(), String> {
        let mut activities = self.suspicious_activities.write().await;
        if let Some(activity) = activities.iter_mut().find(|a| a.id == activity_id) {
            activity.investigation_notes.push(note);
            Ok(())
        } else {
            Err("Suspicious activity not found".to_string())
        }
    }

    pub async fn add_compliance_rule(&self, rule: ComplianceRule) {
        let mut rules = self.compliance_rules.write().await;
        rules.push(rule);
    }

    pub async fn get_compliance_rules(&self, enabled_only: bool) -> Vec<ComplianceRule> {
        let rules = self.compliance_rules.read().await;
        if enabled_only {
            rules.iter().filter(|rule| rule.enabled).cloned().collect()
        } else {
            rules.clone()
        }
    }

    pub async fn update_compliance_rule(&self, rule_id: Uuid, updated_rule: ComplianceRule) -> Result<(), String> {
        let mut rules = self.compliance_rules.write().await;
        if let Some(rule) = rules.iter_mut().find(|r| r.id == rule_id) {
            *rule = updated_rule;
            Ok(())
        } else {
            Err("Compliance rule not found".to_string())
        }
    }

    pub async fn get_high_risk_users(&self) -> Vec<Uuid> {
        let activities = self.suspicious_activities.read().await;
        let mut risk_scores: std::collections::HashMap<Uuid, f64> = std::collections::HashMap::new();

        for activity in activities.iter() {
            let score = risk_scores.entry(activity.user_id).or_insert(0.0);
            *score += activity.risk_score;
        }

        risk_scores
            .into_iter()
            .filter(|(_, score)| *score > 0.7)
            .map(|(user_id, _)| user_id)
            .collect()
    }

    pub async fn get_compliance_report(&self, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> ComplianceReport {
        let applications = self.kyc_applications.read().await;
        let activities = self.suspicious_activities.read().await;

        let applications_in_period: Vec<&KYCApplication> = applications
            .iter()
            .filter(|app| app.submitted_at >= start_date && app.submitted_at <= end_date)
            .collect();

        let activities_in_period: Vec<&SuspiciousActivity> = activities
            .iter()
            .filter(|activity| activity.detected_at >= start_date && activity.detected_at <= end_date)
            .collect();

        ComplianceReport {
            period_start: start_date,
            period_end: end_date,
            total_applications: applications_in_period.len(),
            approved_applications: applications_in_period
                .iter()
                .filter(|app| app.status == KYCStatus::Approved)
                .count(),
            rejected_applications: applications_in_period
                .iter()
                .filter(|app| app.status == KYCStatus::Rejected)
                .count(),
            total_suspicious_activities: activities_in_period.len(),
            confirmed_activities: activities_in_period
                .iter()
                .filter(|activity| activity.status == AlertStatus::Confirmed)
                .count(),
            average_processing_time: 0.0, // Would need to calculate
            generated_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub total_applications: usize,
    pub approved_applications: usize,
    pub rejected_applications: usize,
    pub total_suspicious_activities: usize,
    pub confirmed_activities: usize,
    pub average_processing_time: f64,
    pub generated_at: DateTime<Utc>,
}
