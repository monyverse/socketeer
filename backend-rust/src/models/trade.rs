use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Decimal, Timestamp, TradeSide};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Trade {
    pub id: Id,
    pub market_id: Id,
    pub maker_order_id: Id,
    pub taker_order_id: Id,
    pub price: Decimal,
    pub amount: Decimal,
    pub side: TradeSide,
    pub fee: Decimal,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeResponse {
    pub id: Id,
    pub market_id: Id,
    pub price: Decimal,
    pub amount: Decimal,
    pub side: TradeSide,
    pub fee: Decimal,
    pub created_at: Timestamp,
}
