use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{BaseModel, Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Notification {
    pub id: Id,
    pub user_id: Id,
    pub type_: String,
    pub subject: String,
    pub message: String,
    pub read: bool,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationResponse {
    pub id: Id,
    pub user_id: Id,
    pub type_: String,
    pub subject: String,
    pub message: String,
    pub read: bool,
    pub created_at: Timestamp,
}
