use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Decimal, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BlockchainType {
    Bitcoin,
    Ethereum,
    BinanceSmartChain,
    Polygon,
    Arbitrum,
    Optimism,
    Solana,
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Blockchain {
    pub id: Id,
    pub name: String,
    pub type_: BlockchainType,
    pub rpc_url: String,
    pub confirmations_required: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainResponse {
    pub id: Id,
    pub name: String,
    pub type_: BlockchainType,
    pub rpc_url: String,
    pub confirmations_required: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
