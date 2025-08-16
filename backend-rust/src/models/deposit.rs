use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Decimal, Timestamp, DepositState};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Deposit {
    pub id: Id,
    pub user_id: Id,
    pub currency: String,
    pub amount: Decimal,
    pub tx_hash: String,
    pub confirmations: u32,
    pub state: DepositState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositResponse {
    pub id: Id,
    pub user_id: Id,
    pub currency: String,
    pub amount: Decimal,
    pub tx_hash: String,
    pub confirmations: u32,
    pub state: DepositState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
