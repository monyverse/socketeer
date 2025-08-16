use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Decimal, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Account {
    pub id: Id,
    pub user_id: Id,
    pub balance: Decimal,
    pub locked_balance: Decimal,
    pub currency: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountResponse {
    pub id: Id,
    pub user_id: Id,
    pub balance: Decimal,
    pub locked_balance: Decimal,
    pub currency: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
