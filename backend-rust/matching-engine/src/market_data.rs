use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::sync::RwLock;
use tokio::time::{Duration, Instant};
use tracing::{error, info, warn};

use crate::config::Config;
use crate::metrics::Metrics;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ticker {
    pub market: String,
    pub last_price: rust_decimal::Decimal,
    pub bid: Option<rust_decimal::Decimal>,
    pub ask: Option<rust_decimal::Decimal>,
    pub high: rust_decimal::Decimal,
    pub low: rust_decimal::Decimal,
    pub volume: rust_decimal::Decimal,
    pub change: rust_decimal::Decimal,
    pub change_percent: rust_decimal::Decimal,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    pub market: String,
    pub bids: Vec<(rust_decimal::Decimal, rust_decimal::Decimal)>, // (price, quantity)
    pub asks: Vec<(rust_decimal::Decimal, rust_decimal::Decimal)>, // (price, quantity)
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub market: String,
    pub price: rust_decimal::Decimal,
    pub quantity: rust_decimal::Decimal,
    pub side: String, // "buy" or "sell"
    pub timestamp: i64,
}

#[derive(Debug)]
pub enum MarketDataMessage {
    TickerUpdate(Ticker),
    OrderBookUpdate(OrderBookSnapshot),
    TradeUpdate(Trade),
    Shutdown,
}

pub struct MarketDataPublisher {
    sender: mpsc::UnboundedSender<MarketDataMessage>,
    config: Config,
    metrics: Arc<Metrics>,
}

impl MarketDataPublisher {
    pub fn new(config: Config, metrics: Arc<Metrics>) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();

        let processor = MarketDataProcessor::new(config.clone(), metrics.clone());
        tokio::spawn(processor.run(receiver));

        Self {
            sender,
            config,
            metrics,
        }
    }

    pub fn publish_ticker(&self, ticker: Ticker) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(MarketDataMessage::TickerUpdate(ticker))?;
        self.metrics.increment_ticker_updates();
        Ok(())
    }

    pub fn publish_orderbook(
        &self,
        snapshot: OrderBookSnapshot,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.sender
            .send(MarketDataMessage::OrderBookUpdate(snapshot))?;
        self.metrics.increment_orderbook_updates();
        Ok(())
    }

    pub fn publish_trade(&self, trade: Trade) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(MarketDataMessage::TradeUpdate(trade))?;
        self.metrics.increment_trade_updates();
        Ok(())
    }

    pub fn shutdown(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(MarketDataMessage::Shutdown)?;
        Ok(())
    }
}

struct MarketDataProcessor {
    config: Config,
    metrics: Arc<Metrics>,
    websocket_connections: Arc<RwLock<HashMap<String, tokio::sync::mpsc::UnboundedSender<String>>>>,
    redis_client: Option<redis::Client>,
    rabbitmq_connection: Option<lapin::Connection>,
}

impl MarketDataProcessor {
    fn new(config: Config, metrics: Arc<Metrics>) -> Self {
        // Initialize Redis client
        let redis_client = config
            .redis
            .url
            .as_ref()
            .and_then(|url| redis::Client::open(url.as_str()).ok());

        // Initialize RabbitMQ connection
        let rabbitmq_connection = config.rabbitmq.url.as_ref().and_then(|url| {
            lapin::Connection::connect(url.as_str(), Default::default())
                .now_or_never()?
                .ok()
        });

        Self {
            config,
            metrics,
            websocket_connections: Arc::new(RwLock::new(HashMap::new())),
            redis_client,
            rabbitmq_connection,
        }
    }

    async fn run(mut self, mut receiver: mpsc::UnboundedReceiver<MarketDataMessage>) {
        info!("Market data processor started");

        while let Some(message) = receiver.recv().await {
            let start = Instant::now();

            match message {
                MarketDataMessage::TickerUpdate(ticker) => {
                    if let Err(e) = self.broadcast_ticker(ticker).await {
                        error!("Failed to broadcast ticker: {}", e);
                    }
                }
                MarketDataMessage::OrderBookUpdate(snapshot) => {
                    if let Err(e) = self.broadcast_orderbook(snapshot).await {
                        error!("Failed to broadcast orderbook: {}", e);
                    }
                }
                MarketDataMessage::TradeUpdate(trade) => {
                    if let Err(e) = self.broadcast_trade(trade).await {
                        error!("Failed to broadcast trade: {}", e);
                    }
                }
                MarketDataMessage::Shutdown => {
                    info!("Market data processor shutting down");
                    break;
                }
            }

            let duration = start.elapsed();
            self.metrics.record_market_data_broadcast_time(duration);
        }

        info!("Market data processor stopped");
    }

    async fn broadcast_ticker(&self, ticker: Ticker) -> Result<(), Box<dyn std::error::Error>> {
        let ticker_json = serde_json::to_string(&ticker)?;
        let topic = format!("market.{}.ticker", ticker.market);

        // Broadcast to WebSocket connections
        self.broadcast_to_websockets(&topic, &ticker_json).await;

        // Publish to Redis pub/sub
        if let Some(ref redis_client) = self.redis_client {
            if let Ok(mut conn) = redis_client.get_async_connection().await {
                let _: Result<(), redis::RedisError> = redis::cmd("PUBLISH")
                    .arg(&topic)
                    .arg(&ticker_json)
                    .execute_async(&mut conn)
                    .await;
            }
        }

        // Publish to RabbitMQ
        if let Some(ref connection) = self.rabbitmq_connection {
            if let Ok(channel) = connection.create_channel().await {
                let _ = channel
                    .basic_publish(
                        "market_data",
                        &topic,
                        lapin::BasicPublishOptions::default(),
                        &ticker_json.as_bytes(),
                        lapin::BasicProperties::default(),
                    )
                    .await;
            }
        }

        Ok(())
    }

    async fn broadcast_orderbook(
        &self,
        snapshot: OrderBookSnapshot,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let snapshot_json = serde_json::to_string(&snapshot)?;
        let topic = format!("market.{}.orderbook", snapshot.market);

        // Broadcast to WebSocket connections
        self.broadcast_to_websockets(&topic, &snapshot_json).await;

        // Publish to Redis pub/sub
        if let Some(ref redis_client) = self.redis_client {
            if let Ok(mut conn) = redis_client.get_async_connection().await {
                let _: Result<(), redis::RedisError> = redis::cmd("PUBLISH")
                    .arg(&topic)
                    .arg(&snapshot_json)
                    .execute_async(&mut conn)
                    .await;
            }
        }

        // Publish to RabbitMQ
        if let Some(ref connection) = self.rabbitmq_connection {
            if let Ok(channel) = connection.create_channel().await {
                let _ = channel
                    .basic_publish(
                        "market_data",
                        &topic,
                        lapin::BasicPublishOptions::default(),
                        &snapshot_json.as_bytes(),
                        lapin::BasicProperties::default(),
                    )
                    .await;
            }
        }

        Ok(())
    }

    async fn broadcast_trade(&self, trade: Trade) -> Result<(), Box<dyn std::error::Error>> {
        let trade_json = serde_json::to_string(&trade)?;
        let topic = format!("market.{}.trades", trade.market);

        // Broadcast to WebSocket connections
        self.broadcast_to_websockets(&topic, &trade_json).await;

        // Publish to Redis pub/sub
        if let Some(ref redis_client) = self.redis_client {
            if let Ok(mut conn) = redis_client.get_async_connection().await {
                let _: Result<(), redis::RedisError> = redis::cmd("PUBLISH")
                    .arg(&topic)
                    .arg(&trade_json)
                    .execute_async(&mut conn)
                    .await;
            }
        }

        // Publish to RabbitMQ
        if let Some(ref connection) = self.rabbitmq_connection {
            if let Ok(channel) = connection.create_channel().await {
                let _ = channel
                    .basic_publish(
                        "market_data",
                        &topic,
                        lapin::BasicPublishOptions::default(),
                        &trade_json.as_bytes(),
                        lapin::BasicProperties::default(),
                    )
                    .await;
            }
        }

        Ok(())
    }

    async fn broadcast_to_websockets(&self, topic: &str, message: &str) {
        let connections = self.websocket_connections.read().await;
        let mut disconnected = Vec::new();

        for (connection_id, sender) in connections.iter() {
            if let Err(_) = sender.send(message.to_string()) {
                disconnected.push(connection_id.clone());
            }
        }

        // Remove disconnected connections
        if !disconnected.is_empty() {
            drop(connections);
            let mut connections = self.websocket_connections.write().await;
            for id in disconnected {
                connections.remove(&id);
            }
        }
    }

    pub async fn add_websocket_connection(
        &self,
        connection_id: String,
        sender: tokio::sync::mpsc::UnboundedSender<String>,
    ) {
        let mut connections = self.websocket_connections.write().await;
        connections.insert(connection_id, sender);
    }

    pub async fn remove_websocket_connection(&self, connection_id: &str) {
        let mut connections = self.websocket_connections.write().await;
        connections.remove(connection_id);
    }
}
