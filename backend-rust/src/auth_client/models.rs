use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

// Token validation models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenValidationRequest {
    pub token: String,
    pub required_permissions: Option<Vec<String>>,
    pub required_risk_level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenValidationResponse {
    pub valid: bool,
    pub user_id: Option<Uuid>,
    pub email: Option<String>,
    pub permissions: Vec<String>,
    pub risk_level: String,
    pub kyc_level: i32,
    pub kyc_verified: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

// KYC models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KycStatusRequest {
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KycStatusResponse {
    pub user_id: Uuid,
    pub kyc_level: i32,
    pub kyc_status: String,
    pub verification_status: String,
    pub risk_score: f64,
    pub documents_verified: bool,
    pub identity_verified: bool,
    pub address_verified: bool,
    pub last_updated: DateTime<Utc>,
}

// AML models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmlCheckRequest {
    pub user_id: Uuid,
    pub transaction_type: String,
    pub amount: String,
    pub currency: String,
    pub source_address: Option<String>,
    pub destination_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmlCheckResponse {
    pub user_id: Uuid,
    pub transaction_id: Uuid,
    pub risk_level: String,
    pub risk_score: f64,
    pub suspicious_activity: bool,
    pub sanctions_match: bool,
    pub pep_match: bool,
    pub recommended_action: String,
    pub check_timestamp: DateTime<Utc>,
}

// Risk assessment models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessmentRequest {
    pub user_id: Uuid,
    pub action_type: String,
    pub context: serde_json::Value,
    pub client_info: Option<ClientInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessmentResponse {
    pub user_id: Uuid,
    pub risk_level: String,
    pub risk_score: f64,
    pub risk_factors: Vec<String>,
    pub recommended_action: String,
    pub requires_additional_verification: bool,
    pub assessment_timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    pub ip_address: String,
    pub user_agent: String,
    pub country: Option<String>,
    pub city: Option<String>,
    pub device_fingerprint: Option<String>,
    pub session_id: Option<String>,
}

// User profile models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfileRequest {
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfileResponse {
    pub user_id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub role: String,
    pub permissions: Vec<String>,
    pub kyc_level: i32,
    pub kyc_status: String,
    pub risk_level: String,
    pub account_status: String,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
}

// Session management models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionValidationRequest {
    pub session_id: String,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionValidationResponse {
    pub valid: bool,
    pub user_id: Option<Uuid>,
    pub session_data: Option<serde_json::Value>,
    pub expires_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

// Health check models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResponse {
    pub status: String,
    pub version: String,
    pub uptime: u64,
    pub services: serde_json::Value,
}
