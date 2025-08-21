use std::sync::Arc;
use tracing::{info, error};

mod config;
mod database;
mod models;
mod api;
mod services;
mod trading;
mod blockchain;
mod notifications;
mod monitoring;
mod middleware;
mod session;
mod mock_data;

// Phase 2: Infrastructure Upgrade Modules
mod networking;
mod loadbalancing;

// Phase 3E: Integration and Enhancement Modules
mod auth_client;
mod risk_management;
mod compliance;

// Phase 3F: Production Deployment Modules
mod testing;
mod deployment;
mod algorithmic_trading;
mod portfolio_management;

use config::Config;
use database::Database;
use api::ApiServer;
use services::Services;
use monitoring::Metrics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    info!("🚀 Starting Orbitex Backend...");

    // Load configuration
    let config = match Config::load() {
        Ok(cfg) => {
            info!("✅ Configuration loaded successfully");
            cfg
        }
        Err(e) => {
            error!("❌ Failed to load configuration: {}", e);
            return Err(e.into());
        }
    };

    // Initialize database connection
    let database = match Database::new(&config.database, &config.redis).await {
        Ok(db) => {
            info!("✅ Database connection established");
            db
        }
        Err(e) => {
            error!("❌ Failed to connect to database: {}", e);
            error!("❌ Railway database connection failed. Please check your Railway credentials.");
            error!("❌ Make sure the Railway databases are running and accessible.");
            return Err(e.into());
        }
    };

    // Initialize metrics
    let metrics = match Metrics::new() {
        Ok(m) => {
            info!("✅ Metrics system initialized");
            Arc::new(m)
        }
        Err(e) => {
            error!("❌ Failed to initialize metrics: {}", e);
            return Err(e.into());
        }
    };

    // Initialize services
    let services = match Services::new(database, config.clone(), metrics.clone()).await {
        Ok(svc) => {
            info!("✅ Services initialized successfully");
            Arc::new(svc)
        }
        Err(e) => {
            error!("❌ Failed to initialize services: {}", e);
            return Err(e.into());
        }
    };

    // Initialize API server
    let api_server = match ApiServer::new(
        services,
        config.api.clone(),
        config,
        metrics,
    ).await {
        Ok(server) => {
            info!("✅ API server initialized successfully");
            server
        }
        Err(e) => {
            error!("❌ Failed to initialize API server: {}", e);
            return Err(e.into());
        }
    };

    info!("🎯 Starting API server...");
    
    // Run the API server
    match api_server.run().await {
        Ok(_) => {
            info!("✅ API server stopped gracefully");
            Ok(())
        }
        Err(e) => {
            error!("❌ API server error: {}", e);
            Err(e.into())
        }
    }
}
