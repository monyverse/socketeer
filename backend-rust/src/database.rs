use sqlx::{PgPool, postgres::PgPoolOptions};
use redis::{Client as RedisClient, aio::ConnectionManager};
use std::time::Duration;
use crate::config::DatabaseConfig;
use tracing::{info, error};

#[derive(Clone)]
pub struct Database {
    pub postgres: PgPool,
    pub redis: ConnectionManager,
}

impl Database {
    pub async fn new(config: &DatabaseConfig) -> Result<Self, Box<dyn std::error::Error>> {
        info!("Initializing database connections...");

        // Initialize PostgreSQL connection pool
        let postgres = PgPoolOptions::new()
            .max_connections(config.max_connections)
            .acquire_timeout(Duration::from_secs(config.connection_timeout))
            .idle_timeout(Duration::from_secs(300))
            .max_lifetime(Duration::from_secs(1800))
            .connect(&config.postgres_url)
            .await?;

        info!("PostgreSQL connection pool established");

        // Initialize Redis connection
        let redis_client = RedisClient::open(config.postgres_url.replace("postgresql://", "redis://"))?;
        let redis = ConnectionManager::new(redis_client).await?;

        info!("Redis connection established");

        Ok(Self { postgres, redis })
    }

    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Check PostgreSQL
        sqlx::query("SELECT 1").execute(&self.postgres).await?;
        
        // Check Redis - simplified for now
        // TODO: Implement proper Redis health check
        info!("Redis health check skipped for now");
        
        Ok(())
    }

    pub async fn run_migrations(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Running database migrations...");
        sqlx::migrate!("./migrations").run(&self.postgres).await?;
        info!("Database migrations completed");
        Ok(())
    }
}
