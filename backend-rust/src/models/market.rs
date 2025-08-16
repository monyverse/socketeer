use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Decimal, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Market {
    pub id: Id,
    pub name: String,
    pub base_currency: String,
    pub quote_currency: String,
    pub min_price: Decimal,
    pub max_price: Decimal,
    pub min_amount: Decimal,
    pub max_amount: Decimal,
    pub price_precision: u32,
    pub amount_precision: u32,
    pub fee: Decimal,
    pub state: MarketState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketState {
    Active,
    Inactive,
    Maintenance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMarketRequest {
    pub name: String,
    pub base_currency: String,
    pub quote_currency: String,
    pub min_price: Decimal,
    pub max_price: Decimal,
    pub min_amount: Decimal,
    pub max_amount: Decimal,
    pub price_precision: u32,
    pub amount_precision: u32,
    pub fee: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketResponse {
    pub id: Id,
    pub name: String,
    pub base_currency: String,
    pub quote_currency: String,
    pub min_price: Decimal,
    pub max_price: Decimal,
    pub min_amount: Decimal,
    pub max_amount: Decimal,
    pub price_precision: u32,
    pub amount_precision: u32,
    pub fee: Decimal,
    pub state: MarketState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
