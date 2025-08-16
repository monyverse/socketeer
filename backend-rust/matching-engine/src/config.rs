use config::{Config as ConfigFile, Environment, File};
use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub api: ApiConfig,
    pub market_data: MarketDataConfig,
    pub performance: PerformanceConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub rabbitmq: RabbitMQConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub host: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
    pub rate_limit_requests: u32,
    pub rate_limit_window: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDataConfig {
    pub broadcast_interval_ms: u64,
    pub max_orderbook_depth: usize,
    pub websocket_enabled: bool,
    pub websocket_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    pub order_processing_batch_size: usize,
    pub max_order_queue_size: usize,
    pub cpu_affinity: Vec<u32>,
    pub memory_pool_size: usize,
    pub lock_timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub postgres_url: String,
    pub pool_size: u32,
    pub max_connections: u32,
    pub connection_timeout: u64,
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
            // Add environment variables with prefix "MATCHING_ENGINE_"
            .add_source(Environment::with_prefix("MATCHING_ENGINE").separator("_"))
            .build()?;

        config.try_deserialize()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api: ApiConfig {
                host: "0.0.0.0".to_string(),
                port: 8080,
                cors_origins: vec!["*".to_string()],
                rate_limit_requests: 10000,
                rate_limit_window: 60,
            },
            market_data: MarketDataConfig {
                broadcast_interval_ms: 100,
                max_orderbook_depth: 100,
                websocket_enabled: true,
                websocket_port: 8081,
            },
            performance: PerformanceConfig {
                order_processing_batch_size: 1000,
                max_order_queue_size: 100000,
                cpu_affinity: vec![0, 1, 2, 3],
                memory_pool_size: 1024 * 1024 * 100, // 100MB
                lock_timeout_ms: 1000,
            },
            database: DatabaseConfig {
                postgres_url: "postgresql://orbitex:password@localhost:5432/orbitex".to_string(),
                pool_size: 10,
                max_connections: 100,
                connection_timeout: 30,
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
        }
    }
}
