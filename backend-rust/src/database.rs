use sqlx::{PgPool, postgres::PgPoolOptions};
use redis::{Client as RedisClient, aio::ConnectionManager};
use std::time::Duration;
use crate::config::{DatabaseConfig, RedisConfig};
use tracing::{info, error};

#[derive(Clone)]
pub struct Database {
    pub postgres: PgPool,
    pub redis: Option<ConnectionManager>,
}

impl Database {
    pub async fn new(config: &DatabaseConfig, redis_config: &RedisConfig) -> Result<Self, Box<dyn std::error::Error>> {
        info!("Initializing database connections...");

        // Initialize PostgreSQL connection pool
        info!("Attempting to connect to PostgreSQL with URL: {}", config.postgres_url);
        let postgres = PgPoolOptions::new()
            .max_connections(config.max_connections)
            .acquire_timeout(Duration::from_secs(config.connection_timeout))
            .idle_timeout(Duration::from_secs(300))
            .max_lifetime(Duration::from_secs(1800))
            .connect(&config.postgres_url)
            .await?;

        info!("PostgreSQL connection pool established");

        // Initialize Redis connection
        info!("Attempting to connect to Redis with URL: {}", redis_config.url);
        let redis_client = RedisClient::open(redis_config.url.clone())?;
        let redis_manager = ConnectionManager::new(redis_client).await?;
        
        info!("Redis connection established");
        
        Ok(Self { postgres, redis: Some(redis_manager) })
    }

    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Check PostgreSQL
        sqlx::query("SELECT 1").execute(&self.postgres).await?;
        
        // Check Redis
        if let Some(redis) = &self.redis {
            let _: () = redis::cmd("PING").query_async(&mut redis.clone()).await?;
        }
        
        Ok(())
    }

    pub async fn run_migrations(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Running database migrations...");
        sqlx::migrate!("./migrations").run(&self.postgres).await?;
        info!("Database migrations completed");
        Ok(())
    }
}
