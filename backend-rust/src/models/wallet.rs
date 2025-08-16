use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Decimal, Timestamp, WalletState};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Wallet {
    pub id: Id,
    pub user_id: Id,
    pub currency: String,
    pub address: String,
    pub balance: Decimal,
    pub locked_balance: Decimal,
    pub state: WalletState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletResponse {
    pub id: Id,
    pub user_id: Id,
    pub currency: String,
    pub address: String,
    pub balance: Decimal,
    pub locked_balance: Decimal,
    pub state: WalletState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
