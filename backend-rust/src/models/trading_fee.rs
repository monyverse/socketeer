use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use crate::models::{Id, BaseModel};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TradingFee {
    pub id: Id,
    pub group: String,
    pub market_id: String,
    pub market_type: String,
    pub maker: Decimal,
    pub taker: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTradingFeeRequest {
    pub group: String,
    pub market_id: String,
    pub market_type: String,
    pub maker: Decimal,
    pub taker: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTradingFeeRequest {
    pub group: Option<String>,
    pub market_id: Option<String>,
    pub market_type: Option<String>,
    pub maker: Option<Decimal>,
    pub taker: Option<Decimal>,
}
