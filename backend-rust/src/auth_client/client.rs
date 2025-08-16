use std::sync::Arc;
use std::time::Duration;
use reqwest::Client;
use tokio::sync::RwLock;
use serde_json::json;
use tracing::{info, warn, error};

use crate::config::Config;
use super::{
    models::*,
    error::AuthClientError,
};

#[derive(Clone)]
pub struct AuthClient {
    client: Client,
    base_url: String,
    timeout: Duration,
    cache: Arc<RwLock<std::collections::HashMap<String, (TokenValidationResponse, chrono::DateTime<chrono::Utc>)>>>,
    cache_ttl: Duration,
}

impl AuthClient {
    pub fn new(config: &Config) -> Result<Self, AuthClientError> {
        let timeout = Duration::from_secs(10);
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| AuthClientError::ConfigurationError(e.to_string()))?;

        let base_url = config.auth_service_url.clone();
        if base_url.is_empty() {
            return Err(AuthClientError::ConfigurationError("Auth service URL not configured".to_string()));
        }

        Ok(Self {
            client,
            base_url,
            timeout,
            cache: Arc::new(RwLock::new(std::collections::HashMap::new())),
            cache_ttl: Duration::from_secs(300), // 5 minutes cache
        })
    }

    /// Validate JWT token with auth service
    pub async fn validate_token(
        &self,
        token: &str,
        required_permissions: Option<Vec<String>>,
        required_risk_level: Option<String>,
    ) -> Result<TokenValidationResponse, AuthClientError> {
        // Check cache first
        if let Some(cached) = self.get_cached_token(token).await {
            return Ok(cached);
        }

        let request = TokenValidationRequest {
            token: token.to_string(),
            required_permissions,
            required_risk_level,
        };

        let response = self.client
            .post(&format!("{}/api/v1/auth/validate", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("Auth service request failed: {}", e);
                AuthClientError::HttpError(e)
            })?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AuthClientError::TokenValidationError(error_text));
        }

        let validation_response: TokenValidationResponse = response.json().await?;
        
        // Cache the response if valid
        if validation_response.valid {
            self.cache_token(token, &validation_response).await;
        }

        Ok(validation_response)
    }

    /// Get KYC status for a user
    pub async fn get_kyc_status(&self, user_id: uuid::Uuid) -> Result<KycStatusResponse, AuthClientError> {
        let request = KycStatusRequest { user_id };

        let response = self.client
            .post(&format!("{}/api/v1/kyc/status", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("KYC status request failed: {}", e);
                AuthClientError::HttpError(e)
            })?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AuthClientError::KycError(error_text));
        }

        let kyc_response: KycStatusResponse = response.json().await?;
        Ok(kyc_response)
    }

    /// Perform AML check for a transaction
    pub async fn perform_aml_check(&self, request: AmlCheckRequest) -> Result<AmlCheckResponse, AuthClientError> {
        let response = self.client
            .post(&format!("{}/api/v1/aml/check", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("AML check request failed: {}", e);
                AuthClientError::HttpError(e)
            })?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AuthClientError::AmlError(error_text));
        }

        let aml_response: AmlCheckResponse = response.json().await?;
        Ok(aml_response)
    }

    /// Perform risk assessment
    pub async fn assess_risk(&self, request: RiskAssessmentRequest) -> Result<RiskAssessmentResponse, AuthClientError> {
        let response = self.client
            .post(&format!("{}/api/v1/risk/assess", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("Risk assessment request failed: {}", e);
                AuthClientError::HttpError(e)
            })?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AuthClientError::RiskError(error_text));
        }

        let risk_response: RiskAssessmentResponse = response.json().await?;
        Ok(risk_response)
    }

    /// Get user profile
    pub async fn get_user_profile(&self, user_id: uuid::Uuid) -> Result<UserProfileResponse, AuthClientError> {
        let request = UserProfileRequest { user_id };

        let response = self.client
            .post(&format!("{}/api/v1/users/profile", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("User profile request failed: {}", e);
                AuthClientError::HttpError(e)
            })?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AuthClientError::AuthenticationError(error_text));
        }

        let profile_response: UserProfileResponse = response.json().await?;
        Ok(profile_response)
    }

    /// Validate session
    pub async fn validate_session(&self, session_id: &str, user_id: uuid::Uuid) -> Result<SessionValidationResponse, AuthClientError> {
        let request = SessionValidationRequest {
            session_id: session_id.to_string(),
            user_id,
        };

        let response = self.client
            .post(&format!("{}/api/v1/session/validate", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("Session validation request failed: {}", e);
                AuthClientError::HttpError(e)
            })?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AuthClientError::AuthenticationError(error_text));
        }

        let session_response: SessionValidationResponse = response.json().await?;
        Ok(session_response)
    }

    /// Health check
    pub async fn health_check(&self) -> Result<HealthCheckResponse, AuthClientError> {
        let response = self.client
            .get(&format!("{}/health", self.base_url))
            .send()
            .await
            .map_err(|e| {
                error!("Health check request failed: {}", e);
                AuthClientError::HttpError(e)
            })?;

        if !response.status().is_success() {
            return Err(AuthClientError::ServiceUnavailable("Auth service health check failed".to_string()));
        }

        let health_response: HealthCheckResponse = response.json().await?;
        Ok(health_response)
    }

    // Cache management methods
    async fn get_cached_token(&self, token: &str) -> Option<TokenValidationResponse> {
        let cache = self.cache.read().await;
        if let Some((cached_response, cached_time)) = cache.get(token) {
            let now = chrono::Utc::now();
            let age = now.signed_duration_since(*cached_time);
            if age.num_seconds() < self.cache_ttl.as_secs() as i64 {
                return Some(cached_response.clone());
            }
        }
        None
    }

    async fn cache_token(&self, token: &str, response: &TokenValidationResponse) {
        let mut cache = self.cache.write().await;
        cache.insert(token.to_string(), (response.clone(), chrono::Utc::now()));
    }

    /// Clear expired cache entries
    pub async fn cleanup_cache(&self) {
        let mut cache = self.cache.write().await;
        let now = chrono::Utc::now();
        cache.retain(|_, (_, cached_time)| {
            let age = now.signed_duration_since(*cached_time);
            age.num_seconds() < self.cache_ttl.as_secs() as i64
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[tokio::test]
    async fn test_auth_client_creation() {
        let config = Config::default();
        let client = AuthClient::new(&config);
        assert!(client.is_ok());
    }

    #[tokio::test]
    async fn test_health_check() {
        let config = Config::default();
        let client = AuthClient::new(&config).unwrap();
        let result = client.health_check().await;
        // This will fail if auth service is not running, which is expected
        assert!(result.is_err());
    }
}
