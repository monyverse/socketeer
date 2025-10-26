use axum::{
    extract::{Path, Query, State},
    http::{StatusCode, HeaderMap},
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use serde_json::json;

use crate::api::ApiServer;
use crate::middleware::auth::{auth_extractor, UserClaims};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AdminUserResponse {
    pub id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub role: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminUserUpdateRequest {
    pub role: Option<String>,
    pub status: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminMetrics {
    pub total_users: u64,
    pub active_users: u64,
    pub new_users_today: u64,
    pub pending_kyc: u64,
    pub frozen_accounts: u64,
    pub total_sessions: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub search: Option<String>,
    pub role: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub limit: u32,
    pub total_pages: u32,
}

pub fn admin_routes() -> Router<Arc<ApiServer>> {
    Router::new()
        .route("/metrics", get(get_admin_metrics))
        .route("/users", get(list_users))
        .route("/users/:id", get(get_user))
        // .route("/users/:id", put(update_user))
        // .route("/users/:id/status", put(update_user_status))
        // .route("/users/:id/role", put(update_user_role))
        .route("/users/:id/freeze", post(freeze_user))
        .route("/users/:id/unfreeze", post(unfreeze_user))
        .route("/users/:id/sessions", get(get_user_sessions))
        .route("/users/:id/sessions", delete(terminate_user_sessions))
        .route("/kyc/pending", get(get_pending_kyc))
        .route("/kyc/:id/approve", post(approve_kyc))
        // .route("/kyc/:id/reject", post(reject_kyc))
        .route("/sessions", get(list_sessions))
        .route("/sessions/:id", delete(terminate_session))
        .route("/logs", get(get_system_logs))
}

async fn get_admin_metrics(
    State(state): State<Arc<ApiServer>>,
    headers: HeaderMap,
) -> Result<Json<AdminMetrics>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock admin metrics
    let metrics = AdminMetrics {
        total_users: 1000,
        active_users: 750,
        new_users_today: 25,
        pending_kyc: 50,
        frozen_accounts: 10,
        total_sessions: 500,
    };

    Ok(Json(metrics))
}

async fn list_users(
    State(state): State<Arc<ApiServer>>,
    Query(params): Query<PaginationParams>,
    headers: HeaderMap,
) -> Result<Json<PaginatedResponse<AdminUserResponse>>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock users data
    let mock_users = vec![
        AdminUserResponse {
            id: Uuid::new_v4(),
            email: "user1@example.com".to_string(),
            username: Some("user1".to_string()),
            role: "member".to_string(),
            status: "active".to_string(),
            created_at: Utc::now(),
            last_login: Some(Utc::now()),
        },
        AdminUserResponse {
            id: Uuid::new_v4(),
            email: "user2@example.com".to_string(),
            username: Some("user2".to_string()),
            role: "member".to_string(),
            status: "active".to_string(),
            created_at: Utc::now(),
            last_login: Some(Utc::now()),
        }
    ];

    let total_pages = (mock_users.len() as f64 / params.limit.unwrap_or(50) as f64).ceil() as u32;

    Ok(Json(PaginatedResponse {
        data: mock_users.clone(),
        total: mock_users.len() as u64,
        page: params.page.unwrap_or(1),
        limit: params.limit.unwrap_or(50),
        total_pages,
    }))
}

async fn get_user(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock user data
    let user = AdminUserResponse {
        id: user_id,
        email: "user@example.com".to_string(),
        username: Some("user".to_string()),
        role: "member".to_string(),
        status: "active".to_string(),
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn update_user(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    Json(update_data): Json<AdminUserUpdateRequest>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock updated user
    let user = AdminUserResponse {
        id: user_id,
        email: update_data.email.unwrap_or_else(|| "user@example.com".to_string()),
        username: Some("user".to_string()),
        role: update_data.role.unwrap_or_else(|| "member".to_string()),
        status: update_data.status.unwrap_or_else(|| "active".to_string()),
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn update_user_status(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    Json(status): Json<String>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock updated user
    let user = AdminUserResponse {
        id: user_id,
        email: "user@example.com".to_string(),
        username: Some("user".to_string()),
        role: "member".to_string(),
        status,
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn update_user_role(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    Json(role): Json<String>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock updated user
    let user = AdminUserResponse {
        id: user_id,
        email: "user@example.com".to_string(),
        username: Some("user".to_string()),
        role,
        status: "active".to_string(),
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn freeze_user(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock frozen user
    let user = AdminUserResponse {
        id: user_id,
        email: "user@example.com".to_string(),
        username: Some("user".to_string()),
        role: "member".to_string(),
        status: "frozen".to_string(),
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn unfreeze_user(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock unfrozen user
    let user = AdminUserResponse {
        id: user_id,
        email: "user@example.com".to_string(),
        username: Some("user".to_string()),
        role: "member".to_string(),
        status: "active".to_string(),
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn get_user_sessions(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<Vec<serde_json::Value>>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock sessions data
    let sessions = vec![
        json!({
            "id": "session-1",
            "user_id": user_id,
            "created_at": Utc::now(),
            "last_activity": Utc::now(),
            "ip_address": "192.168.1.1"
        })
    ];

    Ok(Json(sessions))
}

async fn terminate_user_sessions(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(StatusCode::OK)
}

async fn get_pending_kyc(
    State(state): State<Arc<ApiServer>>,
    Query(params): Query<PaginationParams>,
    headers: HeaderMap,
) -> Result<Json<PaginatedResponse<AdminUserResponse>>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin or compliance permissions
    if !current_user.permissions.contains(&"admin".to_string()) && !current_user.permissions.contains(&"compliance".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock pending KYC data
    let mock_users = vec![
        AdminUserResponse {
            id: Uuid::new_v4(),
            email: "kyc_user@example.com".to_string(),
            username: Some("kyc_user".to_string()),
            role: "member".to_string(),
            status: "pending_kyc".to_string(),
            created_at: Utc::now(),
            last_login: Some(Utc::now()),
        }
    ];

    let total_pages = (mock_users.len() as f64 / params.limit.unwrap_or(50) as f64).ceil() as u32;

    Ok(Json(PaginatedResponse {
        data: mock_users.clone(),
        total: mock_users.len() as u64,
        page: params.page.unwrap_or(1),
        limit: params.limit.unwrap_or(50),
        total_pages,
    }))
}

async fn approve_kyc(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin or compliance permissions
    if !current_user.permissions.contains(&"admin".to_string()) && !current_user.permissions.contains(&"compliance".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock approved KYC user
    let user = AdminUserResponse {
        id: user_id,
        email: "user@example.com".to_string(),
        username: Some("user".to_string()),
        role: "member".to_string(),
        status: "active".to_string(),
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn reject_kyc(
    State(state): State<Arc<ApiServer>>,
    Path(user_id): Path<Uuid>,
    Json(reason): Json<String>,
    headers: HeaderMap,
) -> Result<Json<AdminUserResponse>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin or compliance permissions
    if !current_user.permissions.contains(&"admin".to_string()) && !current_user.permissions.contains(&"compliance".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock rejected KYC user
    let user = AdminUserResponse {
        id: user_id,
        email: "user@example.com".to_string(),
        username: Some("user".to_string()),
        role: "member".to_string(),
        status: "kyc_rejected".to_string(),
        created_at: Utc::now(),
        last_login: Some(Utc::now()),
    };

    Ok(Json(user))
}

async fn list_sessions(
    State(state): State<Arc<ApiServer>>,
    Query(params): Query<PaginationParams>,
    headers: HeaderMap,
) -> Result<Json<PaginatedResponse<serde_json::Value>>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock sessions data
    let sessions = vec![
        json!({
            "id": "session-1",
            "user_id": Uuid::new_v4(),
            "created_at": Utc::now(),
            "last_activity": Utc::now(),
            "ip_address": "192.168.1.1"
        })
    ];

    let total_pages = (sessions.len() as f64 / params.limit.unwrap_or(50) as f64).ceil() as u32;

    Ok(Json(PaginatedResponse {
        data: sessions.clone(),
        total: sessions.len() as u64,
        page: params.page.unwrap_or(1),
        limit: params.limit.unwrap_or(50),
        total_pages,
    }))
}

async fn terminate_session(
    State(state): State<Arc<ApiServer>>,
    Path(session_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(StatusCode::OK)
}

async fn get_system_logs(
    State(state): State<Arc<ApiServer>>,
    Query(params): Query<PaginationParams>,
    headers: HeaderMap,
) -> Result<Json<PaginatedResponse<HashMap<String, serde_json::Value>>>, StatusCode> {
    // Extract authentication
    let current_user = auth_extractor(headers, State(state.clone())).await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Check if user has admin permissions
    if !current_user.permissions.contains(&"admin".to_string()) {
        return Err(StatusCode::FORBIDDEN);
    }

    // Mock system logs
    let mut log_entry = HashMap::new();
    log_entry.insert("timestamp".to_string(), json!(Utc::now()));
    log_entry.insert("level".to_string(), json!("info"));
    log_entry.insert("message".to_string(), json!("System log entry"));

    let logs = vec![log_entry];

    let total_pages = (logs.len() as f64 / params.limit.unwrap_or(50) as f64).ceil() as u32;

    Ok(Json(PaginatedResponse {
        data: logs.clone(),
        total: logs.len() as u64,
        page: params.page.unwrap_or(1),
        limit: params.limit.unwrap_or(50),
        total_pages,
    }))
}
