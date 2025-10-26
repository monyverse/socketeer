use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use crate::models::{Beneficiary, BeneficiaryState};
use crate::api_v2::BeneficiaryQuery;

pub async fn get_all_beneficiaries(
    pool: &PgPool,
    query: &BeneficiaryQuery,
) -> Result<Vec<Beneficiary>, sqlx::Error> {
    let mut sql = "SELECT * FROM beneficiaries WHERE 1=1".to_string();
    let mut param_count = 1;

    if let Some(currency) = &query.currency {
        sql.push_str(&format!(" AND currency = ${}", param_count));
        param_count += 1;
    }

    if let Some(state) = &query.state {
        sql.push_str(&format!(" AND state = ${}", param_count));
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

    let mut query_builder = sqlx::query_as::<_, Beneficiary>(&sql);
    
    if let Some(currency) = &query.currency {
        query_builder = query_builder.bind(currency);
    }
    
    if let Some(state) = &query.state {
        query_builder = query_builder.bind(state);
    }

    let beneficiaries = query_builder.fetch_all(pool).await?;

    Ok(beneficiaries)
}

pub async fn get_beneficiary_by_id(
    pool: &PgPool,
    beneficiary_id: i32,
    user_id: &str,
) -> Result<Beneficiary, sqlx::Error> {
    let beneficiary = sqlx::query_as::<_, Beneficiary>(
        "SELECT * FROM beneficiaries WHERE id = $1 AND user_id = $2"
    )
    .bind(beneficiary_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(beneficiary)
}

pub async fn create_beneficiary(
    pool: &PgPool,
    user_id: &str,
    request: &crate::api_v2::CreateBeneficiaryRequest,
) -> Result<Beneficiary, sqlx::Error> {
    let beneficiary = sqlx::query_as::<_, Beneficiary>(
        r#"
        INSERT INTO beneficiaries (user_id, name, description, data, currency, state, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#
    )
    .bind(user_id)
    .bind(&request.name)
    .bind(&request.description)
    .bind(&request.data)
    .bind(&request.currency)
    .bind(BeneficiaryState::Pending)
    .bind(Utc::now())
    .bind(Utc::now())
    .fetch_one(pool)
    .await?;

    Ok(beneficiary)
}

pub async fn activate_beneficiary(
    pool: &PgPool,
    beneficiary_id: i32,
    user_id: &str,
    pin: &i32,
) -> Result<Beneficiary, sqlx::Error> {
    let beneficiary = sqlx::query_as::<_, Beneficiary>(
        r#"
        UPDATE beneficiaries 
        SET state = $1, updated_at = $2
        WHERE id = $3 AND user_id = $4
        RETURNING *
        "#
    )
    .bind(BeneficiaryState::Active)
    .bind(Utc::now())
    .bind(beneficiary_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(beneficiary)
}

pub async fn delete_beneficiary(
    pool: &PgPool,
    beneficiary_id: i32,
    user_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM beneficiaries WHERE id = $1 AND user_id = $2")
        .bind(beneficiary_id)
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn resend_pin(
    pool: &PgPool,
    beneficiary_id: i32,
    user_id: &Uuid,
) -> Result<(), sqlx::Error> {
    // In a real implementation, you would generate a new PIN and send it
    // For now, we'll just update the sent_at timestamp
    
    sqlx::query(
        "UPDATE beneficiaries SET sent_at = $1, updated_at = $2 WHERE id = $3 AND uid = $4"
    )
    .bind(Utc::now())
    .bind(Utc::now())
    .bind(beneficiary_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(())
}
