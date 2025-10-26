use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use crate::models::{Id, BaseModel};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WithdrawLimit {
    pub id: Id,
    pub group: String,
    pub kyc_level: String,
    pub limit_24_hour: Decimal,
    pub limit_1_month: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWithdrawLimitRequest {
    pub group: String,
    pub kyc_level: String,
    pub limit_24_hour: Decimal,
    pub limit_1_month: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateWithdrawLimitRequest {
    pub group: Option<String>,
    pub kyc_level: Option<String>,
    pub limit_24_hour: Option<Decimal>,
    pub limit_1_month: Option<Decimal>,
}
