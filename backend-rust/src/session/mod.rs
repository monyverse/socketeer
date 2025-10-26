use crate::config::Config;
use crate::middleware::UserClaims;
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use anyhow::{Result, anyhow};
use chrono::{DateTime, Utc, Duration};
use tracing::{info, warn, error};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub device_fingerprint: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionData {
    pub user_claims: UserClaims,
    pub session_info: SessionInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub device_fingerprint: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
}

pub struct SessionManager {
    config: Config,
    redis: Option<ConnectionManager>,
    auth_service_url: String,
    http_client: reqwest::Client,
    session_cache: Arc<RwLock<std::collections::HashMap<String, SessionData>>>,
}

impl SessionManager {
    pub fn new(config: Config, redis: Option<ConnectionManager>) -> Self {
        let auth_service_url = config.auth_service_url.clone();
        
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            config,
            redis,
            auth_service_url,
            http_client,
            session_cache: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Create a new session for a user
    pub async fn create_session(
        &self,
        user_id: Uuid,
        token: String,
        ip_address: Option<String>,
        user_agent: Option<String>,
        device_fingerprint: Option<String>,
    ) -> Result<Session, anyhow::Error> {
        let session_id = Uuid::new_v4();
        let now = Utc::now();
        let expires_at = now + Duration::seconds(self.config.security.session_timeout as i64);

        let session = Session {
            id: session_id,
            user_id,
            token: token.clone(),
            created_at: now,
            expires_at,
            last_activity: now,
            ip_address,
            user_agent,
            device_fingerprint,
            is_active: true,
        };

        // Store session in Redis
        self.store_session_in_redis(&session).await?;

        // Notify auth service about session creation
        self.notify_auth_service_session_created(&session).await?;

        info!("Created session {} for user {}", session_id, user_id);
        Ok(session)
    }

    /// Validate a session
    pub async fn validate_session(&self, session_id: &str) -> Result<UserClaims, anyhow::Error> {
        // Check cache first
        if let Some(session_data) = self.get_cached_session(session_id).await? {
            if Utc::now().timestamp() < session_data.user_claims.exp {
                self.update_session_activity(session_id).await?;
                return Ok(session_data.user_claims);
            } else {
                // Remove expired session from cache
                self.remove_cached_session(session_id).await?;
            }
        }

        // Get session from Redis
        let session = self.get_session_from_redis(session_id).await?;
        
        if !session.is_active {
            return Err(anyhow!("Session is inactive"));
        }

        if Utc::now() > session.expires_at {
            return Err(anyhow!("Session has expired"));
        }

        // Validate token with auth service
        let user_claims = self.validate_token_with_auth_service(&session.token).await?;

        // Cache session data
        let session_data = SessionData {
            user_claims: user_claims.clone(),
            session_info: SessionInfo {
                ip_address: session.ip_address.clone(),
                user_agent: session.user_agent.clone(),
                device_fingerprint: session.device_fingerprint.clone(),
                created_at: session.created_at,
                last_activity: session.last_activity,
            },
        };

        self.cache_session(session_id, &session_data).await?;
        self.update_session_activity(session_id).await?;

        info!("Validated session {} for user {}", session_id, user_claims.user_id);
        Ok(user_claims)
    }

    /// Invalidate a session
    pub async fn invalidate_session(&self, session_id: &str) -> Result<(), anyhow::Error> {
        // Remove from Redis if available
        if let Some(redis) = &self.redis {
            let session_key = format!("session:{}", session_id);
            let _: () = redis::cmd("DEL")
                .arg(&session_key)
                .query_async(&mut redis.clone())
                .await?;
        }

        // Remove from cache
        self.remove_cached_session(session_id).await?;

        // Notify auth service
        self.notify_auth_service_session_invalidated(session_id).await?;

        info!("Invalidated session {}", session_id);
        Ok(())
    }

    /// Get all active sessions for a user
    pub async fn get_user_sessions(&self, user_id: Uuid) -> Result<Vec<Session>, anyhow::Error> {
        if let Some(redis) = &self.redis {
            let pattern = format!("session:*");
            let keys: Vec<String> = redis::cmd("KEYS")
                .arg(&pattern)
                .query_async(&mut redis.clone())
                .await?;

            let mut sessions = Vec::new();
            for key in keys {
                if let Ok(session) = self.get_session_from_redis(&key[8..]).await {
                    if session.user_id == user_id && session.is_active {
                        sessions.push(session);
                    }
                }
            }

            Ok(sessions)
        } else {
            // Redis not available, return empty list
            warn!("Redis not available, returning empty session list");
            Ok(Vec::new())
        }
    }

    /// Store session in Redis
    async fn store_session_in_redis(&self, session: &Session) -> Result<(), anyhow::Error> {
        if let Some(redis) = &self.redis {
            let session_key = format!("session:{}", session.id);
            let session_json = serde_json::to_string(session)?;
            
            let _: () = redis::cmd("SETEX")
                .arg(&session_key)
                .arg(self.config.security.session_timeout)
                .arg(&session_json)
                .query_async(&mut redis.clone())
                .await?;
        } else {
            warn!("Redis not available, session not stored");
        }

        Ok(())
    }

    /// Get session from Redis
    async fn get_session_from_redis(&self, session_id: &str) -> Result<Session, anyhow::Error> {
        if let Some(redis) = &self.redis {
            let session_key = format!("session:{}", session_id);
            let session_json: Option<String> = redis::cmd("GET")
                .arg(&session_key)
                .query_async(&mut redis.clone())
                .await?;

            match session_json {
                Some(json) => {
                    let session: Session = serde_json::from_str(&json)?;
                    Ok(session)
                }
                None => Err(anyhow!("Session not found")),
            }
        } else {
            Err(anyhow!("Redis not available"))
        }
    }

    /// Update session activity
    async fn update_session_activity(&self, session_id: &str) -> Result<(), anyhow::Error> {
        if let Some(redis) = &self.redis {
            let session_key = format!("session:{}", session_id);
            let now = Utc::now();
            
            // Update last_activity in Redis
            let _: () = redis::cmd("HSET")
                .arg(&session_key)
                .arg("last_activity")
                .arg(now.timestamp())
                .query_async(&mut redis.clone())
                .await?;
        }

        // Update cache
        let mut cache = self.session_cache.write().await;
        if let Some(session_data) = cache.get_mut(session_id) {
            session_data.session_info.last_activity = Utc::now();
        }

        Ok(())
    }

    /// Get cached session
    async fn get_cached_session(&self, session_id: &str) -> Result<Option<SessionData>, anyhow::Error> {
        let cache = self.session_cache.read().await;
        Ok(cache.get(session_id).cloned())
    }

    /// Cache session
    async fn cache_session(&self, session_id: &str, session_data: &SessionData) -> Result<(), anyhow::Error> {
        let mut cache = self.session_cache.write().await;
        cache.insert(session_id.to_string(), session_data.clone());
        Ok(())
    }

    /// Remove cached session
    async fn remove_cached_session(&self, session_id: &str) -> Result<(), anyhow::Error> {
        let mut cache = self.session_cache.write().await;
        cache.remove(session_id);
        Ok(())
    }

    /// Validate token with auth service
    async fn validate_token_with_auth_service(&self, token: &str) -> Result<UserClaims, anyhow::Error> {
        let url = format!("{}/auth/validate-token", self.auth_service_url);
        
        let request = crate::middleware::TokenValidationRequest {
            token: token.to_string(),
        };

        let response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(anyhow!("Auth service returned error: {}", response.status()));
        }

        let validation_response: crate::middleware::TokenValidationResponse = response.json().await?;
        
        if !validation_response.valid {
            return Err(anyhow!("Token validation failed: {}", 
                validation_response.error.unwrap_or_else(|| "Unknown error".to_string())));
        }

        validation_response.claims
            .ok_or_else(|| anyhow!("No claims returned from auth service"))
    }

    /// Notify auth service about session creation
    async fn notify_auth_service_session_created(&self, session: &Session) -> Result<(), anyhow::Error> {
        let url = format!("{}/auth/session/created", self.auth_service_url);
        
        let _response = self.http_client
            .post(&url)
            .json(session)
            .send()
            .await?;

        Ok(())
    }

    /// Notify auth service about session invalidation
    async fn notify_auth_service_session_invalidated(&self, session_id: &str) -> Result<(), anyhow::Error> {
        let url = format!("{}/auth/session/invalidated", self.auth_service_url);
        
        let request = serde_json::json!({
            "session_id": session_id,
            "invalidated_at": Utc::now(),
        });

        let _response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        Ok(())
    }

    /// Clean up expired sessions
    pub async fn cleanup_expired_sessions(&self) -> Result<(), anyhow::Error> {
        if let Some(redis) = &self.redis {
            let pattern = "session:*";
            let keys: Vec<String> = redis::cmd("KEYS")
                .arg(pattern)
                .query_async(&mut redis.clone())
                .await?;

            let now = Utc::now();
            let mut expired_count = 0;

            for key in keys {
                if let Ok(session) = self.get_session_from_redis(&key[8..]).await {
                    if now > session.expires_at {
                        self.invalidate_session(&session.id.to_string()).await?;
                        expired_count += 1;
                    }
                }
            }

            if expired_count > 0 {
                info!("Cleaned up {} expired sessions", expired_count);
            }
        } else {
            warn!("Redis not available, skipping session cleanup");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_session_creation() {
        // This test would need proper setup with Redis and auth service
        // For now, we'll just test the basic structure
        let config = Config::default();
        // let redis_client = redis::Client::open("redis://localhost").unwrap();
        // let redis_manager = ConnectionManager::new(redis_client).await.unwrap();
        
        // let session_manager = SessionManager::new(config, redis_manager);
        // assert_eq!(session_manager.auth_service_url, "http://localhost:3001");
    }
}
