use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuthClientError {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("Authentication failed: {0}")]
    AuthenticationError(String),
    
    #[error("Token validation failed: {0}")]
    TokenValidationError(String),
    
    #[error("KYC verification failed: {0}")]
    KycError(String),
    
    #[error("AML check failed: {0}")]
    AmlError(String),
    
    #[error("Risk assessment failed: {0}")]
    RiskError(String),
    
    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),
    
    #[error("Invalid response format: {0}")]
    InvalidResponse(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
}

impl From<serde_json::Error> for AuthClientError {
    fn from(err: serde_json::Error) -> Self {
        AuthClientError::InvalidResponse(err.to_string())
    }
}
