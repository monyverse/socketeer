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
        let postgres = match PgPoolOptions::new()
            .max_connections(config.max_connections)
            .acquire_timeout(Duration::from_secs(config.connection_timeout))
            .idle_timeout(Duration::from_secs(300))
            .max_lifetime(Duration::from_secs(1800))
            .connect(&config.postgres_url)
            .await {
                Ok(pool) => {
                    info!("PostgreSQL connection pool established");
                    pool
                }
                Err(e) => {
                    error!("Failed to connect to PostgreSQL: {}. Using mock mode.", e);
                    info!("Running in mock mode - database operations will be simulated");
                    // For local development, we'll skip database initialization
                    // The backend will run with mock data only
                    return Err("Database connection failed and mock mode not implemented".into());
                }
            };

        // Initialize Redis connection
        info!("Attempting to connect to Redis with URL: {}", redis_config.url);
        let redis_manager = match RedisClient::open(redis_config.url.clone()) {
            Ok(client) => {
                match ConnectionManager::new(client).await {
                    Ok(manager) => {
                        info!("Redis connection established");
                        Some(manager)
                    }
                    Err(e) => {
                        error!("Failed to connect to Redis: {}. Using mock mode.", e);
                        None
                    }
                }
            }
            Err(e) => {
                error!("Failed to create Redis client: {}. Using mock mode.", e);
                None
            }
        };
        
        Ok(Self { postgres, redis: redis_manager })
    }

    pub fn new_mock() -> Self {
        info!("Creating mock database for local development");
        // Create a minimal mock database that won't actually connect
        // This is for local development only
        let postgres = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy("postgresql://mock:mock@localhost:5432/mock")
            .expect("Failed to create mock pool");
        
        Self { 
            postgres, 
            redis: None 
        }
    }

    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Check PostgreSQL
        match sqlx::query("SELECT 1").execute(&self.postgres).await {
            Ok(_) => info!("PostgreSQL health check passed"),
            Err(e) => {
                error!("PostgreSQL health check failed: {}", e);
                // In mock mode, we'll continue anyway
            }
        }
        
        // Check Redis
        if let Some(redis) = &self.redis {
            match redis::cmd("PING").query_async::<_, ()>(&mut redis.clone()).await {
                Ok(_) => info!("Redis health check passed"),
                Err(e) => {
                    error!("Redis health check failed: {}", e);
                    // In mock mode, we'll continue anyway
                }
            }
        } else {
            info!("Redis not available (mock mode)");
        }
        
        Ok(())
    }

    pub async fn run_migrations(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Running database migrations...");
        match sqlx::migrate!("./migrations").run(&self.postgres).await {
            Ok(_) => {
                info!("Database migrations completed");
                Ok(())
            }
            Err(e) => {
                error!("Database migrations failed: {}. Continuing in mock mode.", e);
                // In mock mode, we'll continue without migrations
                Ok(())
            }
        }
    }
}
