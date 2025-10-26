use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use crate::models::{Id, BaseModel};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Beneficiary {
    pub id: Id,
    pub currency: String,
    pub uid: String,
    pub name: String,
    pub description: Option<String>,
    pub data: serde_json::Value,
    pub state: BeneficiaryState,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum BeneficiaryState {
    Pending,
    Active,
    Archived,
}

impl std::fmt::Display for BeneficiaryState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BeneficiaryState::Pending => write!(f, "pending"),
            BeneficiaryState::Active => write!(f, "active"),
            BeneficiaryState::Archived => write!(f, "archived"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBeneficiaryRequest {
    pub currency: String,
    pub name: String,
    pub description: Option<String>,
    pub data: serde_json::Value,
    pub uid: String,
    pub state: Option<BeneficiaryState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateBeneficiaryRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub data: Option<serde_json::Value>,
    pub state: Option<BeneficiaryState>,
}
