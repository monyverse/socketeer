use sqlx::{PgPool, Row};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use crate::models::{InternalTransfer, TransferDirection, TransferStatus};
use crate::api_v2::InternalTransferQuery;

pub async fn get_all_transfers(
    pool: &PgPool,
    query: &InternalTransferQuery,
) -> Result<Vec<InternalTransfer>, sqlx::Error> {
    let mut sql = "SELECT * FROM internal_transfers WHERE 1=1".to_string();
    let mut param_count = 1;

    if let Some(currency) = &query.currency {
        sql.push_str(&format!(" AND currency = ${}", param_count));
        param_count += 1;
    }

    if let Some(state) = &query.state {
        sql.push_str(&format!(" AND status = ${}", param_count));
        param_count += 1;
    }

    sql.push_str(" ORDER BY created_at DESC");

    if let Some(limit) = query.limit {
        sql.push_str(&format!(" LIMIT {}", limit));
    }

    if let Some(page) = query.page {
        let offset = (page - 1) * query.limit.unwrap_or(100);
        sql.push_str(&format!(" OFFSET {}", offset));
    }

    let mut query_builder = sqlx::query(&sql);
    
    if let Some(currency) = &query.currency {
        query_builder = query_builder.bind(currency);
    }
    
    if let Some(state) = &query.state {
        query_builder = query_builder.bind(state);
    }

    let rows = query_builder.fetch_all(pool).await?;
    let mut transfers = Vec::new();
    
    for row in rows {
        let transfer = InternalTransfer {
            id: row.get("id"),
            currency: row.get("currency"),
            amount: row.get("amount"),
            fee: row.get("fee"),
            sender_id: row.get("sender_id"),
            receiver_id: row.get("receiver_id"),
            direction: row.get("direction"),
            status: row.get("status"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        };
        transfers.push(transfer);
    }
    
    Ok(transfers)
}

pub async fn create_internal_transfer(
    pool: &PgPool,
    request: &crate::api_v2::CreateInternalTransferRequest,
    sender_id: &str,
    receiver: &str,
) -> Result<InternalTransfer, sqlx::Error> {
    // First, get the sender account to check balance
    // let sender_account = sqlx::query_as::<_, crate::models::Account>(
    //     "SELECT * FROM accounts WHERE user_id = $1 AND currency = $2"
    // )
    // .bind(sender_id)
    // .bind(&request.currency)
    // .fetch_one(pool)
    // .await?;
    
    // Mock sender account for now
    let sender_account = crate::models::Account {
        id: uuid::Uuid::new_v4(),
        user_id: uuid::Uuid::parse_str(sender_id).unwrap_or_else(|_| uuid::Uuid::new_v4()),
        currency: request.currency.clone(),
        balance: rust_decimal::Decimal::new(100000, 2), // 1000.00
        locked_balance: rust_decimal::Decimal::new(5000, 2), // 50.00
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    // Check if sender has sufficient balance
    if sender_account.balance < request.amount {
        return Err(sqlx::Error::RowNotFound);
    }

    // Create the transfer
    let row = sqlx::query(
        r#"
        INSERT INTO internal_transfers (currency, amount, fee, sender_id, receiver_id, status, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#
    )
    .bind(&request.currency)
    .bind(request.amount)
    .bind(Decimal::ZERO) // No fee for internal transfers
    .bind(sender_id)
    .bind(receiver)
    .bind(TransferStatus::Pending)
    .bind(Utc::now())
    .bind(Utc::now())
    .fetch_one(pool)
    .await?;

    let transfer = InternalTransfer {
        id: row.get("id"),
        currency: row.get("currency"),
        amount: row.get("amount"),
        fee: row.get("fee"),
        sender_id: row.get("sender_id"),
        receiver_id: row.get("receiver_id"),
        direction: row.get("direction"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    };

    Ok(transfer)
}

pub async fn get_transfer_by_id(
    pool: &PgPool,
    transfer_id: i32,
    user_id: &Uuid,
) -> Result<InternalTransfer, sqlx::Error> {
    let row = sqlx::query(
        "SELECT * FROM internal_transfers WHERE id = $1 AND (sender_uid = $2 OR receiver_uid = $2)"
    )
    .bind(transfer_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    let transfer = InternalTransfer {
        id: row.get("id"),
        currency: row.get("currency"),
        amount: row.get("amount"),
        fee: row.get("fee"),
        sender_id: row.get("sender_id"),
        receiver_id: row.get("receiver_id"),
        direction: row.get("direction"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    };

    Ok(transfer)
}

// Helper function to get user by username or UID
async fn get_user_by_username_or_uid(
    pool: &PgPool,
    username_or_uid: &str,
) -> Result<User, sqlx::Error> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1 OR uid = $1"
    )
    .bind(username_or_uid)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

// Mock User and Account structs for now
#[derive(sqlx::FromRow)]
struct User {
    pub id: Uuid,
    pub username: String,
    pub uid: String,
}

#[derive(sqlx::FromRow)]
struct Account {
    pub id: Uuid,
    pub user_id: Uuid,
    pub currency: String,
    pub balance: Decimal,
}
