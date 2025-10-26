use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use anyhow::{Result, anyhow};
use chrono::{DateTime, Utc};
use tracing::{info, warn, error};

use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserClaims {
    pub user_id: Uuid,
    pub email: String,
    pub exp: i64,
    pub iat: i64,
    pub risk_level: Option<String>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedToken {
    pub claims: UserClaims,
    pub cached_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenValidationRequest {
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenValidationResponse {
    pub valid: bool,
    pub claims: Option<UserClaims>,
    pub error: Option<String>,
}

pub struct AuthMiddleware {
    config: Config,
    auth_service_url: String,
    http_client: reqwest::Client,
    cache: Arc<RwLock<HashMap<String, CachedToken>>>,
}

impl AuthMiddleware {
    pub fn new(config: Config) -> Self {
        let auth_service_url = config.auth_service_url.clone();
        
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            config,
            auth_service_url,
            http_client,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Validate token with auth service
    pub async fn validate_token(&self, token: &str) -> Result<UserClaims, anyhow::Error> {
        // Check cache first
        if let Some(cached_token) = self.get_cached_token(token).await? {
            if Utc::now() < cached_token.expires_at {
                info!("Token validated from cache for user {}", cached_token.claims.user_id);
                return Ok(cached_token.claims);
            } else {
                // Remove expired token from cache
                self.remove_cached_token(token).await?;
            }
        }

        // Validate with auth service
        let claims = self.validate_with_auth_service(token).await?;
        
        // Cache the token
        self.cache_token(token, &claims).await?;
        
        info!("Token validated with auth service for user {}", claims.user_id);
        Ok(claims)
    }

    /// Get token from cache
    async fn get_cached_token(&self, token: &str) -> Result<Option<CachedToken>, anyhow::Error> {
        let cache = self.cache.read().await;
        Ok(cache.get(token).cloned())
    }

    /// Cache token
    async fn cache_token(&self, token: &str, claims: &UserClaims) -> Result<(), anyhow::Error> {
        let expires_at = DateTime::from_timestamp(claims.exp, 0)
            .ok_or_else(|| anyhow!("Invalid expiration timestamp"))?;
        
        let cached_token = CachedToken {
            claims: claims.clone(),
            cached_at: Utc::now(),
            expires_at,
        };

        let mut cache = self.cache.write().await;
        cache.insert(token.to_string(), cached_token);
        
        Ok(())
    }

    /// Remove token from cache
    async fn remove_cached_token(&self, token: &str) -> Result<(), anyhow::Error> {
        let mut cache = self.cache.write().await;
        cache.remove(token);
        Ok(())
    }

    /// Validate token with auth service
    async fn validate_with_auth_service(&self, token: &str) -> Result<UserClaims, anyhow::Error> {
        let url = format!("{}/auth/validate-token", self.auth_service_url);
        
        let request = TokenValidationRequest {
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

        let validation_response: TokenValidationResponse = response.json().await?;
        
        if !validation_response.valid {
            return Err(anyhow!("Token validation failed: {}", 
                validation_response.error.unwrap_or_else(|| "Unknown error".to_string())));
        }

        validation_response.claims
            .ok_or_else(|| anyhow!("No claims returned from auth service"))
    }

    /// Extract token from headers
    fn extract_token(headers: &HeaderMap) -> Result<String, anyhow::Error> {
        let auth_header = headers
            .get("Authorization")
            .ok_or_else(|| anyhow!("Missing Authorization header"))?
            .to_str()?;

        if !auth_header.starts_with("Bearer ") {
            return Err(anyhow!("Invalid Authorization header format"));
        }

        let token = auth_header[7..].to_string();
        if token.is_empty() {
            return Err(anyhow!("Empty token"));
        }

        Ok(token)
    }

    /// Check if user has required permission
    pub fn has_permission(claims: &UserClaims, required_permission: &str) -> bool {
        claims.permissions.contains(&required_permission.to_string())
    }

    /// Check if user has required risk level
    pub fn has_risk_level(claims: &UserClaims, max_risk_level: &str) -> bool {
        let risk_level = claims.risk_level.as_deref().unwrap_or("low");
        
        match (risk_level, max_risk_level) {
            ("low", _) => true,
            ("medium", "medium" | "high" | "critical") => true,
            ("high", "high" | "critical") => true,
            ("critical", "critical") => true,
            _ => false,
        }
    }
}

/// Authentication middleware for Axum
pub async fn auth_middleware(
    State(state): State<Arc<AuthMiddleware>>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Skip authentication for certain paths
    let path = request.uri().path();
    if should_skip_auth(path) {
        return Ok(next.run(request).await);
    }

    // Extract token from headers
    let token = match AuthMiddleware::extract_token(&headers) {
        Ok(token) => token,
        Err(e) => {
            warn!("Failed to extract token: {}", e);
            return Err(StatusCode::UNAUTHORIZED);
        }
    };

    // Validate token
    let claims = match state.validate_token(&token).await {
        Ok(claims) => claims,
        Err(e) => {
            warn!("Token validation failed: {}", e);
            return Err(StatusCode::UNAUTHORIZED);
        }
    };

    // Check if token is expired
    let now = Utc::now().timestamp();
    if claims.exp < now {
        warn!("Token expired for user {}", claims.user_id);
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Add claims to request extensions
    request.extensions_mut().insert(claims);

    Ok(next.run(request).await)
}

/// Check if authentication should be skipped for a path
fn should_skip_auth(path: &str) -> bool {
    let skip_paths = [
        "/health",
        "/health/db",
        "/metrics",
        "/api/v2/public",
        "/api/v2/markets",
        "/api/v2/ticker",
        "/api/v2/orderbook",
        "/api/v2/trades",
    ];

    skip_paths.iter().any(|skip_path| path.starts_with(skip_path))
}

/// Extract user claims from request extensions
pub fn extract_claims(request: &Request) -> Result<UserClaims, anyhow::Error> {
    request
        .extensions()
        .get::<UserClaims>()
        .cloned()
        .ok_or_else(|| anyhow!("User claims not found in request"))
}

/// Require specific permission middleware
pub async fn require_permission(
    permission: &str,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let claims = match extract_claims(&request) {
        Ok(claims) => claims,
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    };

    if !AuthMiddleware::has_permission(&claims, permission) {
        warn!("User {} lacks permission: {}", claims.user_id, permission);
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(next.run(request).await)
}

/// Require maximum risk level middleware
pub async fn require_risk_level(
    max_risk_level: &str,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let claims = match extract_claims(&request) {
        Ok(claims) => claims,
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    };

    if !AuthMiddleware::has_risk_level(&claims, max_risk_level) {
        warn!("User {} exceeds risk level: {}", claims.user_id, max_risk_level);
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(next.run(request).await)
}

// Authentication extractor for Axum handlers
pub async fn auth_extractor(
    headers: axum::http::HeaderMap,
    State(state): State<Arc<crate::api::ApiServer>>,
) -> Result<UserClaims, (StatusCode, axum::Json<serde_json::Value>)> {
    // Extract token from Authorization header
    let auth_header = match headers.get("Authorization") {
        Some(h) => h.to_str().ok(),
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({"error": "Authorization header missing"})),
            ))
        }
    };

    let token = match auth_header {
        Some(h) => h.strip_prefix("Bearer "),
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({"error": "Bearer token missing"})),
            ))
        }
    };

    let token = match token {
        Some(t) => t,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({"error": "Bearer token missing"})),
            ))
        }
    };

    // Call external auth service to validate token
    let auth_service_url = state.full_config.auth_service_url.clone();
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{}/api/v1/auth/validate_token", auth_service_url))
        .json(&serde_json::json!({"token": token}))
        .send()
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(serde_json::json!({"error": format!("Auth service communication error: {}", e)})),
            )
        })?;

    let auth_response: TokenValidationResponse = res.json().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(serde_json::json!({"error": format!("Failed to parse auth service response: {}", e)})),
        )
    })?;

    if auth_response.valid {
        if let Some(user_claims) = auth_response.claims {
            Ok(user_claims)
        } else {
            Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({"error": "Invalid token: No user claims returned"})),
            ))
        }
    } else {
        Err((
            StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({"error": auth_response.error.unwrap_or_else(|| "Invalid token".to_string())})),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn test_should_skip_auth() {
        assert!(should_skip_auth("/health"));
        assert!(should_skip_auth("/api/v2/public/markets"));
        assert!(!should_skip_auth("/api/v2/private/orders"));
    }

    #[test]
    fn test_extract_token() {
        let mut headers = HeaderMap::new();
        headers.insert("Authorization", HeaderValue::from_static("Bearer test-token"));
        
        let token = AuthMiddleware::extract_token(&headers).unwrap();
        assert_eq!(token, "test-token");
    }

    #[test]
    fn test_extract_token_missing_header() {
        let headers = HeaderMap::new();
        let result = AuthMiddleware::extract_token(&headers);
        assert!(result.is_err());
    }

    #[test]
    fn test_has_permission() {
        let claims = UserClaims {
            user_id: Uuid::new_v4(),
            email: "test@example.com".to_string(),
            exp: Utc::now().timestamp() + 3600,
            iat: Utc::now().timestamp(),
            risk_level: Some("low".to_string()),
            permissions: vec!["trade".to_string(), "withdraw".to_string()],
        };

        assert!(AuthMiddleware::has_permission(&claims, "trade"));
        assert!(!AuthMiddleware::has_permission(&claims, "admin"));
    }

    #[test]
    fn test_has_risk_level() {
        let claims = UserClaims {
            user_id: Uuid::new_v4(),
            email: "test@example.com".to_string(),
            exp: Utc::now().timestamp() + 3600,
            iat: Utc::now().timestamp(),
            risk_level: Some("medium".to_string()),
            permissions: vec![],
        };

        assert!(AuthMiddleware::has_risk_level(&claims, "high"));
        assert!(!AuthMiddleware::has_risk_level(&claims, "low"));
    }
}
