use axum::{
    extract::{Path, Query, State},
    http::{StatusCode, HeaderMap},
    response::Json,
    routing::{get, post, put, delete, patch},
    Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use serde_json::json;
use rust_decimal::Decimal;

use crate::api::ApiServer;
use crate::middleware::auth::{auth_extractor, UserClaims};

// API Response structures
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub timestamp: DateTime<Utc>,
    pub success: bool,
}

#[derive(Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationInfo,
    pub timestamp: DateTime<Utc>,
    pub success: bool,
}

#[derive(Serialize)]
pub struct PaginationInfo {
    pub page: u32,
    pub limit: u32,
    pub total: u64,
    pub total_pages: u32,
}

// Query parameter structures
#[derive(Deserialize)]
pub struct BalanceQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub nonzero: Option<bool>,
    pub currency_code: Option<String>,
    pub currency_name: Option<String>,
}

#[derive(Deserialize)]
pub struct BeneficiaryQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub currency: Option<String>,
    pub state: Option<String>,
}

#[derive(Deserialize)]
pub struct InternalTransferQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub currency: Option<String>,
    pub state: Option<String>,
}

#[derive(Deserialize)]
pub struct DepositQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub currency: Option<String>,
    pub state: Option<String>,
    pub txid: Option<String>,
    pub time_from: Option<i64>,
    pub time_to: Option<i64>,
}

#[derive(Deserialize)]
pub struct DepositAddressQuery {
    pub address_format: Option<String>,
}

#[derive(Deserialize)]
pub struct WithdrawQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub currency: Option<String>,
    pub state: Option<String>,
    pub rid: Option<String>,
    pub time_from: Option<i64>,
    pub time_to: Option<i64>,
}

#[derive(Deserialize)]
pub struct TransactionQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub currency: Option<String>,
    pub order_by: Option<String>,
    pub time_from: Option<i64>,
    pub time_to: Option<i64>,
    pub deposit_state: Option<String>,
    pub withdraw_state: Option<String>,
    pub txid: Option<String>,
}

#[derive(Deserialize)]
pub struct PnlQuery {
    pub pnl_currency: Option<String>,
}

// Request payload structures
#[derive(Deserialize)]
pub struct CreateBeneficiaryRequest {
    pub currency: String,
    pub name: String,
    pub description: Option<String>,
    pub data: serde_json::Value,
}

#[derive(Deserialize)]
pub struct ActivateBeneficiaryRequest {
    pub pin: i32,
}

#[derive(Deserialize)]
pub struct CreateInternalTransferRequest {
    pub currency: String,
    pub amount: Decimal,
    pub otp: i32,
    pub username_or_uid: String,
}

#[derive(Deserialize)]
pub struct CreateWithdrawRequest {
    pub otp: i32,
    pub beneficiary_id: i32,
    pub currency: String,
    pub amount: Decimal,
    pub note: Option<String>,
}

// Account API endpoints
pub async fn get_balances(
    State(state): State<Arc<ApiServer>>,
    Query(query): Query<BalanceQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<PaginatedResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Use external auth service to get user data
    let user_id = current_user.user_id.to_string();
    
    // For now, return mock data since we're integrating with external auth service
    let mock_accounts = vec![
        json!({
            "currency": "USDC",
            "balance": "1000.00",
            "available": "950.00",
            "locked": "50.00"
        }),
        json!({
            "currency": "BTC",
            "balance": "0.5",
            "available": "0.45",
            "locked": "0.05"
        }),
        json!({
            "currency": "ETH",
            "balance": "2.0",
            "available": "1.8",
            "locked": "0.2"
        })
    ];
    
    let response = PaginatedResponse {
        data: mock_accounts.clone(),
        pagination: PaginationInfo {
            page: query.page.unwrap_or(1),
            limit: query.limit.unwrap_or(100),
            total: mock_accounts.len() as u64,
            total_pages: 1,
        },
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn get_balance_by_currency(
    State(state): State<Arc<ApiServer>>,
    Path(currency): Path<String>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock balance data
    let mock_balance = json!({
        "currency": currency,
        "balance": "1000.00",
        "available": "950.00",
        "locked": "50.00",
        "user_id": current_user.user_id
    });
    
    let response = ApiResponse {
        data: mock_balance,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

// Beneficiary API endpoints
pub async fn get_beneficiaries(
    State(state): State<Arc<ApiServer>>,
    Query(query): Query<BeneficiaryQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<PaginatedResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock beneficiaries data
    let mock_beneficiaries = vec![
        json!({
            "id": 1,
            "name": "John Doe",
            "currency": "USDC",
            "address": "0x1234567890abcdef",
            "state": "active"
        })
    ];
    
    let response = PaginatedResponse {
        data: mock_beneficiaries.clone(),
        pagination: PaginationInfo {
            page: query.page.unwrap_or(1),
            limit: query.limit.unwrap_or(100),
            total: mock_beneficiaries.len() as u64,
            total_pages: 1,
        },
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn get_beneficiary_by_id(
    State(state): State<Arc<ApiServer>>,
    Path(beneficiary_id): Path<i32>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock beneficiary data
    let mock_beneficiary = json!({
        "id": beneficiary_id,
        "name": "John Doe",
        "currency": "USDC",
        "address": "0x1234567890abcdef",
        "state": "active",
        "user_id": current_user.user_id
    });
    
    let response = ApiResponse {
        data: mock_beneficiary,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn create_beneficiary(
    State(state): State<Arc<ApiServer>>,
    Json(payload): Json<CreateBeneficiaryRequest>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock created beneficiary
    let mock_beneficiary = json!({
        "id": 123,
        "name": payload.name,
        "currency": payload.currency,
        "data": payload.data,
        "state": "pending",
        "user_id": current_user.user_id
    });
    
    let response = ApiResponse {
        data: mock_beneficiary,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn activate_beneficiary(
    State(state): State<Arc<ApiServer>>,
    Path(beneficiary_id): Path<i32>,
    Json(payload): Json<ActivateBeneficiaryRequest>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock activated beneficiary
    let mock_beneficiary = json!({
        "id": beneficiary_id,
        "name": "John Doe",
        "currency": "USDC",
        "address": "0x1234567890abcdef",
        "state": "active",
        "user_id": current_user.user_id
    });
    
    let response = ApiResponse {
        data: mock_beneficiary,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn delete_beneficiary(
    State(state): State<Arc<ApiServer>>,
    Path(beneficiary_id): Path<i32>,
    headers: axum::http::HeaderMap,
) -> Result<StatusCode, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock successful deletion
    Ok(StatusCode::NO_CONTENT)
}

// Internal Transfer API endpoints
pub async fn get_internal_transfers(
    State(state): State<Arc<ApiServer>>,
    Query(query): Query<InternalTransferQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<PaginatedResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock internal transfers data
    let mock_transfers = vec![
        json!({
            "id": 1,
            "from_user": current_user.user_id,
            "to_user": "user-456",
            "currency": "USDC",
            "amount": "100.00",
            "state": "completed"
        })
    ];
    
    let response = PaginatedResponse {
        data: mock_transfers.clone(),
        pagination: PaginationInfo {
            page: query.page.unwrap_or(1),
            limit: query.limit.unwrap_or(100),
            total: mock_transfers.len() as u64,
            total_pages: 1,
        },
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn create_internal_transfer(
    State(state): State<Arc<ApiServer>>,
    Json(payload): Json<CreateInternalTransferRequest>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock created transfer
    let mock_transfer = json!({
        "id": 123,
        "from_user": current_user.user_id,
        "to_user": payload.username_or_uid,
        "currency": payload.currency,
        "amount": payload.amount,
        "state": "pending"
    });
    
    let response = ApiResponse {
        data: mock_transfer,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

// Deposit API endpoints
pub async fn get_deposits(
    State(state): State<Arc<ApiServer>>,
    Query(query): Query<DepositQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<PaginatedResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock deposits data
    let mock_deposits = vec![
        json!({
            "id": 1,
            "user_id": current_user.user_id,
            "currency": "USDC",
            "amount": "500.00",
            "txid": "0xabc123",
            "state": "confirmed"
        })
    ];
    
    let response = PaginatedResponse {
        data: mock_deposits.clone(),
        pagination: PaginationInfo {
            page: query.page.unwrap_or(1),
            limit: query.limit.unwrap_or(100),
            total: mock_deposits.len() as u64,
            total_pages: 1,
        },
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn get_deposit_by_txid(
    State(state): State<Arc<ApiServer>>,
    Path(txid): Path<String>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock deposit data
    let mock_deposit = json!({
        "id": 1,
        "user_id": current_user.user_id,
        "currency": "USDC",
        "amount": "500.00",
        "txid": txid,
        "state": "confirmed"
    });
    
    let response = ApiResponse {
        data: mock_deposit,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn get_deposit_address(
    State(state): State<Arc<ApiServer>>,
    Path(currency): Path<String>,
    Query(_query): Query<DepositAddressQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock deposit address
    let mock_address = json!({
        "currency": currency,
        "address": "0x1234567890abcdef",
        "user_id": current_user.user_id
    });
    
    let response = ApiResponse {
        data: mock_address,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

// Withdraw API endpoints
pub async fn get_withdraws(
    State(state): State<Arc<ApiServer>>,
    Query(query): Query<WithdrawQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<PaginatedResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock withdraws data
    let mock_withdraws = vec![
        json!({
            "id": 1,
            "user_id": current_user.user_id,
            "currency": "USDC",
            "amount": "100.00",
            "address": "0xdef456",
            "state": "completed"
        })
    ];
    
    let response = PaginatedResponse {
        data: mock_withdraws.clone(),
        pagination: PaginationInfo {
            page: query.page.unwrap_or(1),
            limit: query.limit.unwrap_or(100),
            total: mock_withdraws.len() as u64,
            total_pages: 1,
        },
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn get_withdraw_sums(
    State(state): State<Arc<ApiServer>>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock withdraw sums
    let mock_sums = json!({
        "user_id": current_user.user_id,
        "total_withdrawn": "1000.00",
        "pending_withdrawals": "50.00"
    });
    
    let response = ApiResponse {
        data: mock_sums,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

pub async fn create_withdraw(
    State(state): State<Arc<ApiServer>>,
    Json(payload): Json<CreateWithdrawRequest>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock created withdraw
    let mock_withdraw = json!({
        "id": 123,
        "user_id": current_user.user_id,
        "currency": payload.currency,
        "amount": payload.amount,
        "beneficiary_id": payload.beneficiary_id,
        "state": "pending"
    });
    
    let response = ApiResponse {
        data: mock_withdraw,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

// Transaction API endpoints
pub async fn get_transactions(
    State(state): State<Arc<ApiServer>>,
    Query(query): Query<TransactionQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<PaginatedResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock transactions data
    let mock_transactions = vec![
        json!({
            "id": 1,
            "user_id": current_user.user_id,
            "type": "deposit",
            "currency": "USDC",
            "amount": "500.00",
            "state": "completed"
        })
    ];
    
    let response = PaginatedResponse {
        data: mock_transactions.clone(),
        pagination: PaginationInfo {
            page: query.page.unwrap_or(1),
            limit: query.limit.unwrap_or(100),
            total: mock_transactions.len() as u64,
            total_pages: 1,
        },
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

// Stats API endpoints
pub async fn get_pnl_stats(
    State(state): State<Arc<ApiServer>>,
    Query(query): Query<PnlQuery>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<serde_json::Value>)> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await?;
    
    // Mock PnL stats
    let mock_pnl = json!({
        "user_id": current_user.user_id,
        "currency": query.pnl_currency.unwrap_or_else(|| "USDC".to_string()),
        "total_pnl": "150.00",
        "realized_pnl": "100.00",
        "unrealized_pnl": "50.00"
    });
    
    let response = ApiResponse {
        data: mock_pnl,
        timestamp: Utc::now(),
        success: true,
    };
    
    Ok(Json(response))
}

// Configure API routes (temporarily disabled)
// pub fn create_account_v2_router() -> Router<Arc<ApiServer>> {
//     Router::new()
//         .route("/balances", get(get_balances))
//         .route("/balances/:currency", get(get_balance_by_currency))
//         .route("/beneficiaries", get(get_beneficiaries))
//         .route("/beneficiaries/:id", get(get_beneficiary_by_id))
//         .route("/beneficiaries", post(create_beneficiary))
//         .route("/beneficiaries/:id/activate", patch(activate_beneficiary))
//         .route("/beneficiaries/:id", delete(delete_beneficiary))
//         .route("/internal_transfers", get(get_internal_transfers))
//         .route("/internal_transfers", post(create_internal_transfer))
//         .route("/deposits", get(get_deposits))
//         .route("/deposits/:txid", get(get_deposit_by_txid))
//         .route("/deposit_address/:currency", get(get_deposit_address))
//         .route("/withdraws", get(get_withdraws))
//         .route("/withdraws/sums", get(get_withdraw_sums))
//         .route("/withdraws", post(create_withdraw))
//         .route("/transactions", get(get_transactions))
//         .route("/stats/pnl", get(get_pnl_stats))
// }
