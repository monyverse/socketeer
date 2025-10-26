// Service modules
pub mod account_service;
pub mod deposit_service;
pub mod withdraw_service;
pub mod transaction_service;
pub mod stats_service;
pub mod notification_service;
pub mod blockchain_service;
pub mod trading_service;
pub mod risk_management_service;
pub mod compliance_service;
pub mod portfolio_service;
pub mod algorithmic_trading_service;
pub mod monitoring_service;
pub mod session_service;
pub mod auth_service;
pub mod market_data_service;
pub mod order_service;
pub mod trade_service;
pub mod wallet_service;
pub mod currency_service;
pub mod user_service;
pub mod api_key_service;
pub mod audit_service;
pub mod kyc_service;
pub mod mfa_service;
pub mod aml_service;
pub mod audit_log_service;
pub mod backup_service;
pub mod deployment_service;
pub mod load_balancing_service;
pub mod networking_service;
pub mod testing_service;
pub mod mock_data_service;
pub mod rabbitmq_service;
pub mod shared_memory_service;
pub mod config_service;
pub mod database_service;
pub mod main_service;

// New service modules for enhanced functionality
pub mod beneficiary_service;
pub mod internal_transfer_service;
pub mod admin_beneficiary_service;
pub mod admin_trading_fee_service;
pub mod admin_withdraw_limit_service;
pub mod admin_internal_transfer_service;

// Services struct for dependency injection
#[derive(Clone)]
pub struct Services {
    pub database: crate::database::Database,
    // pub trading_engine: Option<crate::trading::TradingEngine>,
    // Add other service fields as needed
}

// Additional service methods for API endpoints
impl Services {
    // Wallet management methods
    pub async fn get_user_wallets(&self, _user_id: uuid::Uuid) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }
    
    // Deposit methods
    pub async fn get_user_deposits(&self, _user_id: uuid::Uuid, _currency: &str) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }
    
    pub async fn create_deposit(&self, _user_id: uuid::Uuid, _currency: &str, _amount: rust_decimal::Decimal) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement deposit creation
        Ok(serde_json::json!({"status": "created", "amount": _amount, "currency": _currency}))
    }
    
    pub async fn get_deposit_address(&self, _user_id: uuid::Uuid, _currency: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement deposit address generation
        Ok(Some(serde_json::json!({"address": format!("{}_{}_address", _currency, _user_id), "currency": _currency})))
    }
    
    // Withdrawal methods
    pub async fn get_user_withdrawals(&self, _user_id: uuid::Uuid, _currency: &str) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }
    
    pub async fn create_withdrawal(&self, _user_id: uuid::Uuid, _currency: &str, _amount: rust_decimal::Decimal, _address: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement withdrawal creation
        Ok(serde_json::json!({"status": "created", "amount": _amount, "currency": _currency, "address": _address}))
    }
    
    // User profile methods
    pub async fn get_user_profile(&self, _user_id: uuid::Uuid) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(serde_json::json!({"user_id": _user_id, "status": "active"}))
    }
    
    // API key methods
    pub async fn get_user_api_keys(&self, _user_id: uuid::Uuid) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }
    
    // Balance management methods
    pub async fn update_wallet_balance(&self, _user_id: uuid::Uuid, _currency: &str, _balance_change: rust_decimal::Decimal, _reason: &str) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement balance update logic
        tracing::info!("Updating balance for user {} currency {} change {} reason {}", _user_id, _currency, _balance_change, _reason);
        Ok(())
    }

    pub async fn check_trading_balance(&self, _user_id: uuid::Uuid, _currency: &str, _amount: rust_decimal::Decimal, _side: &crate::models::OrderSide) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement balance check logic
        tracing::info!("Checking trading balance for user {} currency {} amount {} side {:?}", _user_id, _currency, _amount, _side);
        Ok(serde_json::json!({
            "has_sufficient_balance": true,
            "available_balance": _amount,
            "required_amount": _amount,
            "message": "Balance check passed"
        }))
    }

    // API v2 specific methods
    pub async fn get_user_accounts(&self, _user_id: &str) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![
            serde_json::json!({
                "currency": "BTC",
                "balance": 0.0,
                "locked": 0.0
            }),
            serde_json::json!({
                "currency": "ETH",
                "balance": 0.0,
                "locked": 0.0
            }),
            serde_json::json!({
                "currency": "USDT",
                "balance": 0.0,
                "locked": 0.0
            })
        ])
    }

    pub async fn get_user_beneficiaries(&self, _user_id: &str, _currency: &Option<String>) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }

    pub async fn get_beneficiary_by_id(&self, _beneficiary_id: i32, _user_id: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement beneficiary lookup
        Ok(serde_json::json!({"id": _beneficiary_id, "status": "active"}))
    }

    pub async fn create_beneficiary(&self, _user_id: &str, _payload: &crate::api_v2::CreateBeneficiaryRequest) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement beneficiary creation
        Ok(serde_json::json!({"id": 1, "currency": _payload.currency, "name": _payload.name, "status": "pending"}))
    }

    pub async fn activate_beneficiary(&self, _beneficiary_id: i32, _user_id: &str, _pin: &i32) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement beneficiary activation
        Ok(serde_json::json!({"id": _beneficiary_id, "status": "active"}))
    }

    pub async fn delete_beneficiary(&self, _beneficiary_id: i32, _user_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement beneficiary deletion
        Ok(())
    }

    pub async fn get_user_internal_transfers(&self, _user_id: &str, _currency: &Option<String>) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }

    pub async fn create_internal_transfer(&self, _user_id: &str, _payload: &crate::api_v2::CreateInternalTransferRequest) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement internal transfer creation
        Ok(serde_json::json!({"id": 1, "currency": _payload.currency, "amount": _payload.amount, "status": "pending"}))
    }

    pub async fn get_deposit_by_txid(&self, _txid: &str, _user_id: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement deposit lookup by txid
        Ok(serde_json::json!({"txid": _txid, "status": "pending"}))
    }

    pub async fn get_user_withdraws(&self, _user_id: &str, _currency: &Option<String>) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }

    pub async fn create_withdraw(&self, _user_id: &str, _payload: &crate::api_v2::CreateWithdrawRequest) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement withdraw creation
        Ok(serde_json::json!({"status": "created", "amount": _payload.amount, "currency": _payload.currency}))
    }

    pub async fn get_withdraw_sums(&self, _user_id: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement withdraw sums calculation
        Ok(serde_json::json!({"total_withdrawn": 0, "total_fees": 0}))
    }

    pub async fn get_user_transactions(&self, _user_id: &str, _currency: &Option<String>) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        // TODO: Implement with database queries
        Ok(vec![])
    }

    pub async fn get_pnl_stats(&self, _user_id: &str, _pnl_currency: &Option<String>) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        // TODO: Implement PnL stats calculation
        let currency = _pnl_currency.as_deref().unwrap_or("USDT");
        Ok(serde_json::json!({"total_pnl": 0, "currency": currency}))
    }
}

impl Services {
    pub fn new(database: crate::database::Database) -> Self {
        Self { 
            database,
            // trading_engine: None, // Will be set after Services is created to avoid circular dependency
        }
    }
    
    pub fn with_trading_engine(mut self, matching_engine_url: String) -> Self {
        // Create the trading engine with self as the service provider
        // Note: This creates a circular reference that we handle carefully
        let _services_arc = std::sync::Arc::new(self.clone());
        // let trading_engine = crate::trading::TradingEngine::new(services_arc, matching_engine_url);
        // self.trading_engine = Some(trading_engine);
        self
    }
}

#[async_trait::async_trait]
impl crate::trading::TradingServices for Services {
    async fn get_user_wallet(&self, _user_id: uuid::Uuid, _currency: &str) -> Result<crate::models::Wallet, Box<dyn std::error::Error>> {
        // TODO: Implement actual wallet service from database
        use crate::models::*;
        
        // For now, return a mock wallet - will implement with proper database queries
        Ok(Wallet {
            id: uuid::Uuid::new_v4(),
            user_id: _user_id,
            currency: _currency.to_string(),
            balance: rust_decimal::Decimal::ZERO,
            locked_balance: rust_decimal::Decimal::ZERO,
            address: format!("{}_{}_wallet", _currency, _user_id),
            state: crate::models::WalletState::Active,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        })
    }
}

// Re-export commonly used services
pub use account_service::*;
pub use deposit_service::*;
pub use withdraw_service::*;
pub use transaction_service::*;
pub use stats_service::*;
// pub use beneficiary_service::*;
// pub use internal_transfer_service::*;
// pub use admin_beneficiary_service::*;
// pub use admin_trading_fee_service::*;
// pub use admin_withdraw_limit_service::*;
// pub use admin_internal_transfer_service::*;
