use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;
use config::{Config as ConfigFile, Environment, File};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub api: ApiConfig,
    pub trading: TradingConfig,
    pub blockchain: BlockchainConfig,
    pub redis: RedisConfig,
    pub rabbitmq: RabbitMQConfig,
    pub security: SecurityConfig,
    pub monitoring: MonitoringConfig,
    pub notifications: NotificationConfig,
    pub auth_service_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub postgres_url: String,
    pub mysql_url: Option<String>,
    pub pool_size: u32,
    pub max_connections: u32,
    pub connection_timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub host: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
    pub rate_limit_requests: u32,
    pub rate_limit_window: u64,
    pub jwt_secret: String,
    pub jwt_expiration: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingConfig {
    pub matching_engine_url: String,
    pub market_data_url: String,
    pub order_timeout: u64,
    pub max_order_size: f64,
    pub min_order_size: f64,
    pub price_precision: u32,
    pub quantity_precision: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainConfig {
    pub bitcoin_rpc_url: String,
    pub ethereum_rpc_url: String,
    pub confirmation_blocks: u32,
    pub gas_limit: u64,
    pub gas_price: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    pub pool_size: u32,
    pub connection_timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RabbitMQConfig {
    pub url: String,
    pub prefetch_count: u16,
    pub connection_timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub bcrypt_cost: u32,
    pub session_timeout: u64,
    pub max_login_attempts: u32,
    pub lockout_duration: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    pub prometheus_port: u16,
    pub health_check_interval: u64,
    pub metrics_retention_days: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    pub email: Option<EmailConfig>,
    pub sms: Option<SmsConfig>,
    pub push: Option<PushConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailConfig {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: String,
    pub from_address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsConfig {
    pub provider: String,
    pub api_key: String,
    pub api_secret: String,
    pub from_number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushConfig {
    pub provider: String,
    pub api_key: String,
    pub api_secret: String,
}

impl Config {
    pub fn load() -> Result<Self, config::ConfigError> {
        let run_mode = env::var("RUN_MODE").unwrap_or_else(|_| "development".into());

        let config_path = env::var("CONFIG_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("config"));

        let config = ConfigFile::builder()
            // Start with default settings
            .add_source(File::from(config_path.join("default.toml")).required(false))
            // Add environment specific settings
            .add_source(File::from(config_path.join(format!("{}.toml", run_mode))).required(false))
            // Add local settings
            .add_source(File::from(config_path.join("local.toml")).required(false))
            // Add environment variables with prefix "ORBITEX_"
            .add_source(Environment::with_prefix("ORBITEX").separator("_"))
            // Add direct environment variables for Railway compatibility
            .add_source(Environment::default().separator("_"))
            // Add environment variables with custom mapping for database URLs
            .add_source(Environment::with_prefix("").separator("_").try_parsing(true))
            .build()?;

        let mut config: Config = config.try_deserialize()?;
        
        // Override port with PORT environment variable for Cloud Run
        if let Ok(port) = env::var("PORT") {
            if let Ok(port_num) = port.parse::<u16>() {
                config.api.port = port_num;
                tracing::info!("Using PORT environment variable: {}", port_num);
            }
        }
        
        Ok(config)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            database: DatabaseConfig {
                postgres_url: "postgresql://orbitex:password@localhost:5432/orbitex".to_string(),
                mysql_url: None,
                pool_size: 10,
                max_connections: 100,
                connection_timeout: 30,
            },
            api: ApiConfig {
                host: "0.0.0.0".to_string(),
                port: 3000,
                cors_origins: vec!["http://localhost:3000".to_string()],
                rate_limit_requests: 1000,
                rate_limit_window: 60,
                jwt_secret: "your-secret-key".to_string(),
                jwt_expiration: 86400,
            },
            trading: TradingConfig {
                matching_engine_url: "http://localhost:8080".to_string(),
                market_data_url: "http://localhost:8081".to_string(),
                order_timeout: 30,
                max_order_size: 1000000.0,
                min_order_size: 0.0001,
                price_precision: 8,
                quantity_precision: 8,
            },
            blockchain: BlockchainConfig {
                bitcoin_rpc_url: "http://localhost:8332".to_string(),
                ethereum_rpc_url: "http://localhost:8545".to_string(),
                confirmation_blocks: 6,
                gas_limit: 21000,
                gas_price: 20000000000,
            },
            redis: RedisConfig {
                url: "redis://localhost:6379".to_string(),
                pool_size: 10,
                connection_timeout: 5,
            },
            rabbitmq: RabbitMQConfig {
                url: "amqp://guest:guest@localhost:5672".to_string(),
                prefetch_count: 10,
                connection_timeout: 5,
            },
            security: SecurityConfig {
                bcrypt_cost: 12,
                session_timeout: 3600,
                max_login_attempts: 5,
                lockout_duration: 900,
            },
            monitoring: MonitoringConfig {
                prometheus_port: 9090,
                health_check_interval: 30,
                metrics_retention_days: 30,
            },
            notifications: NotificationConfig {
                email: None,
                sms: None,
                push: None,
            },
            auth_service_url: "http://localhost:3001".to_string(),
        }
    }
}
