use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use crate::models::{Id, Decimal, Timestamp, WithdrawState};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Withdraw {
    pub id: Id,
    pub user_id: Id,
    pub currency: String,
    pub amount: Decimal,
    pub fee: Decimal,
    pub address: String,
    pub tx_hash: Option<String>,
    pub state: WithdrawState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawResponse {
    pub id: Id,
    pub user_id: Id,
    pub currency: String,
    pub amount: Decimal,
    pub fee: Decimal,
    pub address: String,
    pub tx_hash: Option<String>,
    pub state: WithdrawState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
