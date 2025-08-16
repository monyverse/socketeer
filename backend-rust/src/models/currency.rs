use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Decimal, Timestamp, CurrencyType};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Currency {
    pub id: Id,
    pub code: String,
    pub name: String,
    pub type_: CurrencyType,
    pub precision: u32,
    pub min_withdraw: Decimal,
    pub max_withdraw: Decimal,
    pub withdraw_fee: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrencyResponse {
    pub id: Id,
    pub code: String,
    pub name: String,
    pub type_: CurrencyType,
    pub precision: u32,
    pub min_withdraw: Decimal,
    pub max_withdraw: Decimal,
    pub withdraw_fee: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
