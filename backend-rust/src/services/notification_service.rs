// Placeholder notification service - to be implemented
use sqlx::PgPool;
use crate::models::*;

pub async fn send_notification(
    _pool: &PgPool,
    _user_id: &str,
    _message: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement actual notification service
    Ok(())
}
