use std::sync::Arc;
use tokio::signal;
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
use networking::{NetworkManager, NetworkConfig};
use loadbalancing::{LoadBalancer, LoadBalancerConfig};

// Phase 3E: Integration and Enhancement imports
use auth_client::AuthClient;
use risk_management::{PositionMonitor, MarginManager, RiskLimits, RiskAlerts};
use compliance::{RegulatoryReporting, AuditTrail};

// Phase 3F: Production Deployment imports
use testing::{IntegrationTests, PerformanceTests, SecurityTests, ComplianceTests, EndToEndTests};
use deployment::{BlueGreenDeployment, MonitoringStack, BackupSystem, CICDPipeline};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter("orbitex_backend=debug,tower_http=debug")
        .init();

    info!("Starting Orbitex Backend v{} (Phase 2 Infrastructure)", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded successfully");

    // Initialize metrics
    let metrics = Arc::new(Metrics::new()?);
    info!("Metrics initialized");

    // Initialize database connections
    let database = Database::new(&config.database, &config.redis).await?;
    info!("Database connections established");

    // Initialize Phase 2 infrastructure components
    let network_config = NetworkConfig::default();
    let network_manager = Arc::new(NetworkManager::new(network_config));
    network_manager.initialize().await?;

    let load_balancer_config = LoadBalancerConfig::default();
    let load_balancer = LoadBalancer::new(load_balancer_config);
    info!("Load balancer initialized");

    // Initialize Phase 3E: Integration and Enhancement services
    let auth_client = Arc::new(AuthClient::new(&config)?);
    let audit_trail = Arc::new(AuditTrail::new(database.clone()));
    let position_monitor = Arc::new(PositionMonitor::new(database.clone()));
    let margin_manager = Arc::new(MarginManager::new(database.clone()));
    let risk_limits = Arc::new(RiskLimits::new(database.clone()));
    let risk_alerts = Arc::new(RiskAlerts::new(database.clone()));
    let regulatory_reporting = Arc::new(RegulatoryReporting::new(database.clone(), audit_trail.clone()));
    
    info!("Phase 3E services initialized");

    // Initialize services
    let services = Arc::new(Services::new(
        database.clone(),
        config.clone(),
        metrics.clone(),
    ).await?);
    info!("Services initialized");

    // Initialize API server
    let api_server = ApiServer::new(
        services.clone(),
        config.api.clone(),
        config.clone(),
        metrics.clone(),
    ).await?;
    info!("API server initialized");

    // Start all services
    let api_handle = tokio::spawn(async move { 
        if let Err(e) = api_server.run().await {
            error!("API server error: {}", e);
        }
    });

    let trading_service = services.trading_service.clone();
    let blockchain_service = services.blockchain_service.clone();
    let notification_service = services.notification_service.clone();
    
    let trading_handle = tokio::spawn(async move { 
        if let Err(e) = trading_service.run().await {
            error!("Trading service error: {}", e);
        }
    });

    let blockchain_handle = tokio::spawn(async move { 
        if let Err(e) = blockchain_service.run().await {
            error!("Blockchain service error: {}", e);
        }
    });

    let notification_handle = tokio::spawn(async move { 
        if let Err(e) = notification_service.run().await {
            error!("Notification service error: {}", e);
        }
    });

    // Start Phase 2 infrastructure components
    let network_manager_clone = network_manager.clone();
    let network_handle = tokio::spawn(async move {
        if let Err(e) = network_manager_clone.start().await {
            error!("Network manager error: {}", e);
        }
    });

    info!("All services started successfully (Phase 2 Infrastructure)");

    // Wait for shutdown signal
    match signal::ctrl_c().await {
        Ok(()) => {
            info!("Received shutdown signal, stopping services...");
        }
        Err(err) => {
            error!("Error waiting for shutdown signal: {}", err);
        }
    }

    // Graceful shutdown
    info!("Shutting down services...");
    
    // Stop Phase 2 services
    if let Err(e) = network_manager.stop().await {
        error!("Error stopping network manager: {}", e);
    }
    
    // Cancel all tasks
    api_handle.abort();
    trading_handle.abort();
    blockchain_handle.abort();
    notification_handle.abort();
    network_handle.abort();

    info!("Orbitex Backend shutdown complete (Phase 2 Infrastructure)");
    Ok(())
}
