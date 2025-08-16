use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::Validate;
use crate::models::{BaseModel, Id, Timestamp};
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Validate)]
pub struct User {
    #[serde(flatten)]
    pub base: BaseModel,
    
    pub email: String,
    pub username: Option<String>,
    pub password_hash: String,
    pub salt: String,
    pub level: i32,
    pub role: UserRole,
    pub state: UserState,
    pub otp_enabled: bool,
    pub otp_secret: Option<String>,
    pub last_login_at: Option<Timestamp>,
    pub last_login_ip: Option<String>,
    pub referral_id: Option<Id>,
    pub kyc_level: i32,
    pub kyc_state: KycState,
    pub phone_number: Option<String>,
    pub phone_verified: bool,
    pub email_verified: bool,
    pub two_factor_enabled: bool,
    pub two_factor_secret: Option<String>,
    pub api_key: Option<String>,
    pub api_secret: Option<String>,
    pub api_permissions: Vec<String>,
    pub api_ips: Vec<String>,
    pub api_enabled: bool,
    pub api_created_at: Option<Timestamp>,
    pub api_last_used_at: Option<Timestamp>,
    pub api_last_used_ip: Option<String>,
    pub api_last_used_user_agent: Option<String>,
    pub api_last_used_path: Option<String>,
    pub api_last_used_method: Option<String>,
    pub api_last_used_params: Option<serde_json::Value>,
    pub api_last_used_response_code: Option<i32>,
    pub api_last_used_response_time: Option<i64>,
    pub api_last_used_response_size: Option<i64>,
    pub api_last_used_response_body: Option<String>,
    pub api_last_used_request_size: Option<i64>,
    pub api_last_used_request_body: Option<String>,
    pub api_last_used_request_headers: Option<serde_json::Value>,
    pub api_last_used_response_headers: Option<serde_json::Value>,
    pub api_last_used_error: Option<String>,
    pub api_last_used_error_code: Option<String>,
    pub api_last_used_error_message: Option<String>,
    pub api_last_used_error_details: Option<serde_json::Value>,
    pub api_last_used_error_stack: Option<String>,
    pub api_last_used_error_context: Option<serde_json::Value>,
    pub api_last_used_error_user_agent: Option<String>,
    pub api_last_used_error_ip: Option<String>,
    pub api_last_used_error_path: Option<String>,
    pub api_last_used_error_method: Option<String>,
    pub api_last_used_error_params: Option<serde_json::Value>,
    pub api_last_used_error_request_size: Option<i64>,
    pub api_last_used_error_request_body: Option<String>,
    pub api_last_used_error_request_headers: Option<serde_json::Value>,
    pub api_last_used_error_response_code: Option<i32>,
    pub api_last_used_error_response_time: Option<i64>,
    pub api_last_used_error_response_size: Option<i64>,
    pub api_last_used_error_response_body: Option<String>,
    pub api_last_used_error_response_headers: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
pub enum UserRole {
    Admin,
    Member,
    Operator,
    Compliance,
    Support,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_state", rename_all = "lowercase")]
pub enum UserState {
    Active,
    Inactive,
    Banned,
    Pending,
    Suspended,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "kyc_state", rename_all = "lowercase")]
pub enum KycState {
    Pending,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub email: String,
    pub username: Option<String>,
    pub password: String,
    pub referral_id: Option<Id>,
    pub phone_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub username: Option<String>,
    pub phone_number: Option<String>,
    pub kyc_level: Option<i32>,
    pub kyc_state: Option<KycState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    pub otp_code: Option<String>,
    pub remember_me: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: User,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyRequest {
    pub permissions: Vec<String>,
    pub ips: Vec<String>,
    pub expires_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyResponse {
    pub api_key: String,
    pub api_secret: String,
    pub permissions: Vec<String>,
    pub ips: Vec<String>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl User {
    pub fn new(
        email: String,
        password_hash: String,
        salt: String,
        referral_id: Option<Id>,
    ) -> Self {
        Self {
            base: BaseModel {
                id: Id::new_v4(),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            email,
            username: None,
            password_hash,
            salt,
            level: 0,
            role: UserRole::Member,
            state: UserState::Pending,
            otp_enabled: false,
            otp_secret: None,
            last_login_at: None,
            last_login_ip: None,
            referral_id,
            kyc_level: 0,
            kyc_state: KycState::Pending,
            phone_number: None,
            phone_verified: false,
            email_verified: false,
            two_factor_enabled: false,
            two_factor_secret: None,
            api_key: None,
            api_secret: None,
            api_permissions: Vec::new(),
            api_ips: Vec::new(),
            api_enabled: false,
            api_created_at: None,
            api_last_used_at: None,
            api_last_used_ip: None,
            api_last_used_user_agent: None,
            api_last_used_path: None,
            api_last_used_method: None,
            api_last_used_params: None,
            api_last_used_response_code: None,
            api_last_used_response_time: None,
            api_last_used_response_size: None,
            api_last_used_response_body: None,
            api_last_used_request_size: None,
            api_last_used_request_body: None,
            api_last_used_request_headers: None,
            api_last_used_response_headers: None,
            api_last_used_error: None,
            api_last_used_error_code: None,
            api_last_used_error_message: None,
            api_last_used_error_details: None,
            api_last_used_error_stack: None,
            api_last_used_error_context: None,
            api_last_used_error_user_agent: None,
            api_last_used_error_ip: None,
            api_last_used_error_path: None,
            api_last_used_error_method: None,
            api_last_used_error_params: None,
            api_last_used_error_request_size: None,
            api_last_used_error_request_body: None,
            api_last_used_error_request_headers: None,
            api_last_used_error_response_code: None,
            api_last_used_error_response_time: None,
            api_last_used_error_response_size: None,
            api_last_used_error_response_body: None,
            api_last_used_error_response_headers: None,
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self.state, UserState::Active)
    }

    pub fn is_admin(&self) -> bool {
        matches!(self.role, UserRole::Admin)
    }

    pub fn can_trade(&self) -> bool {
        self.is_active() && self.kyc_level >= 1
    }

    pub fn can_withdraw(&self) -> bool {
        self.is_active() && self.kyc_level >= 2
    }

    pub fn update_last_login(&mut self, ip: String) {
        self.last_login_at = Some(Utc::now());
        self.last_login_ip = Some(ip);
        self.base.updated_at = Utc::now();
    }
}
