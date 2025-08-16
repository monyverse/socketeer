use std::sync::Arc;
use tokio::signal;
use tracing::{error, info};

mod api;
mod config;
mod market_data;
mod matching;
mod metrics;
mod orderbook;

use api::ApiServer;
use config::Config;
use market_data::MarketDataPublisher;
use matching::MatchingEngine;
use metrics::Metrics;
use orderbook::OrderBook;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging with high-performance settings
    tracing_subscriber::fmt()
        .with_env_filter("matching_engine=debug")
        .with_target(false)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_file(false)
        .with_line_number(false)
        .init();

    info!(
        "Starting Orbitex Matching Engine v{}",
        env!("CARGO_PKG_VERSION")
    );

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded successfully");

    // Initialize metrics
    let metrics = Arc::new(Metrics::new()?);
    info!("Metrics initialized");

    // Initialize order book with lock-free data structures
    let orderbook = Arc::new(OrderBook::new());
    info!("Order book initialized");

    // Initialize matching engine
    let matching_engine = Arc::new(MatchingEngine::new(orderbook.clone(), metrics.clone()));
    info!("Matching engine initialized");

    // Initialize market data publisher
    let market_data_publisher =
        Arc::new(MarketDataPublisher::new(config.market_data.clone(), metrics.clone()).await?);
    info!("Market data publisher initialized");

    // Initialize API server
    let api_server = ApiServer::new(
        matching_engine.clone(),
        market_data_publisher.clone(),
        config.api.clone(),
        metrics.clone(),
    )
    .await?;
    info!("API server initialized");

    // Start all services with high-priority tasks
    let api_handle = tokio::spawn(api_server.run());
    let matching_handle = tokio::spawn(matching_engine.run());
    let market_data_handle = tokio::spawn(market_data_publisher.run());

    info!("All services started successfully");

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

    // Cancel all tasks
    api_handle.abort();
    matching_handle.abort();
    market_data_handle.abort();

    info!("Matching Engine shutdown complete");
    Ok(())
}
