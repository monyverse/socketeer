pub mod user;
pub mod market;
pub mod order;
pub mod trade;
pub mod account;
pub mod wallet;
pub mod deposit;
pub mod withdraw;
pub mod withdraw_limit;
pub mod currency;
pub mod blockchain;
pub mod notification;
pub mod api_key;
pub mod beneficiary;

pub use user::*;
pub use market::*;
pub use order::*;
pub use trade::*;
pub use account::*;
pub use wallet::*;
pub use deposit::*;
pub use withdraw::*;
pub use withdraw_limit::*;
pub use currency::*;
pub use blockchain::*;
pub use notification::*;
pub use api_key::*;
pub use beneficiary::*;

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

// Common traits and types
pub type Id = Uuid;
pub type Decimal = rust_decimal::Decimal;
pub type Timestamp = DateTime<Utc>;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BaseModel {
    pub id: Id,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderType {
    Market,
    Limit,
    StopLoss,
    TakeProfit,
    StopLossLimit,
    TakeProfitLimit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderState {
    Pending,
    Open,
    PartiallyFilled,
    Filled,
    Cancelled,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TradeSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DepositState {
    Pending,
    Processing,
    Completed,
    Failed,
    Cancelled,
}

impl std::fmt::Display for DepositState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DepositState::Pending => write!(f, "pending"),
            DepositState::Processing => write!(f, "processing"),
            DepositState::Completed => write!(f, "completed"),
            DepositState::Failed => write!(f, "failed"),
            DepositState::Cancelled => write!(f, "cancelled"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WithdrawState {
    Pending,
    Processing,
    Completed,
    Failed,
    Cancelled,
    Rejected,
}

impl std::fmt::Display for WithdrawState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WithdrawState::Pending => write!(f, "pending"),
            WithdrawState::Processing => write!(f, "processing"),
            WithdrawState::Completed => write!(f, "completed"),
            WithdrawState::Failed => write!(f, "failed"),
            WithdrawState::Cancelled => write!(f, "cancelled"),
            WithdrawState::Rejected => write!(f, "rejected"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WalletState {
    Active,
    Inactive,
    Locked,
}

impl std::fmt::Display for WalletState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WalletState::Active => write!(f, "active"),
            WalletState::Inactive => write!(f, "inactive"),
            WalletState::Locked => write!(f, "locked"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CurrencyType {
    Fiat,
    Crypto,
    Token,
}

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

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "transfer_direction", rename_all = "lowercase")]
pub enum TransferDirection {
    Inbound,
    Outbound,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "transfer_status", rename_all = "lowercase")]
pub enum TransferStatus {
    Pending,
    Processing,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalTransfer {
    pub id: Id,
    pub currency: String,
    pub amount: Decimal,
    pub fee: Decimal,
    pub sender_id: String,
    pub receiver_id: String,
    pub direction: TransferDirection,
    pub status: TransferStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
