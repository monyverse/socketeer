use std::sync::Arc;
use lapin::{Connection, Channel, BasicProperties, options::BasicPublishOptions};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{info, warn, error, debug};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

use crate::models::{OrderSide, OrderType};
use crate::trading::{OrderStatus, CreateOrderRequest, OrderResponse};

/// RabbitMQ message types for enhanced trading communication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RabbitMQMessage {
    OrderSubmitted {
        order_id: Uuid,
        user_id: Uuid,
        market: String,
        side: OrderSide,
        order_type: OrderType,
        quantity: Decimal,
        price: Option<Decimal>,
        timestamp: DateTime<Utc>,
    },
    OrderUpdated {
        order_id: Uuid,
        status: OrderStatus,
        filled_quantity: Decimal,
        remaining_quantity: Decimal,
        average_price: Option<Decimal>,
        timestamp: DateTime<Utc>,
    },
    TradeExecuted {
        trade_id: Uuid,
        market: String,
        side: OrderSide,
        quantity: Decimal,
        price: Decimal,
        fee: Decimal,
        timestamp: DateTime<Utc>,
    },
    MarketDataUpdate {
        market: String,
        last_price: Decimal,
        volume: Decimal,
        timestamp: DateTime<Utc>,
    },
    SystemAlert {
        level: String,
        message: String,
        timestamp: DateTime<Utc>,
    },
}

/// RabbitMQ Integration for enhanced trading communication
pub struct RabbitMQIntegration {
    connection: Option<Connection>,
    channel: Option<Channel>,
    config: RabbitMQConfig,
    is_connected: Arc<RwLock<bool>>,
}

#[derive(Debug, Clone)]
pub struct RabbitMQConfig {
    pub url: String,
    pub exchange_name: String,
    pub order_queue: String,
    pub update_queue: String,
    pub trade_queue: String,
    pub market_data_queue: String,
    pub alert_queue: String,
}

impl Default for RabbitMQConfig {
    fn default() -> Self {
        Self {
            url: std::env::var("RABBITMQ_URL")
                .unwrap_or_else(|_| "amqp://localhost:5672".to_string()),
            exchange_name: "orbitex.trading".to_string(),
            order_queue: "trading.orders".to_string(),
            update_queue: "trading.updates".to_string(),
            trade_queue: "trading.trades".to_string(),
            market_data_queue: "trading.market_data".to_string(),
            alert_queue: "trading.alerts".to_string(),
        }
    }
}

impl RabbitMQIntegration {
    pub fn new(config: RabbitMQConfig) -> Self {
        info!("🔧 Initializing RabbitMQ Integration...");
        
        Self {
            connection: None,
            channel: None,
            config,
            is_connected: Arc::new(RwLock::new(false)),
        }
    }

    pub async fn connect(&mut self) -> Result<(), RabbitMQError> {
        info!("🔌 Connecting to RabbitMQ...");
        
        match Connection::connect(&self.config.url, Default::default()).await {
            Ok(connection) => {
                info!("✅ RabbitMQ connection established");
                self.connection = Some(connection);
                
                // Create channel
                if let Some(conn) = &self.connection {
                    match conn.create_channel().await {
                        Ok(channel) => {
                            info!("✅ RabbitMQ channel created");
                            self.channel = Some(channel);
                            
                            // Setup queues and exchanges
                            self.setup_queues().await?;
                            
                            *self.is_connected.write().await = true;
                            Ok(())
                        }
                        Err(e) => {
                            error!("❌ Failed to create RabbitMQ channel: {}", e);
                            Err(RabbitMQError::ConnectionError(e.to_string()))
                        }
                    }
                } else {
                    Err(RabbitMQError::ConnectionError("No connection available".to_string()))
                }
            }
            Err(e) => {
                error!("❌ Failed to connect to RabbitMQ: {}", e);
                Err(RabbitMQError::ConnectionError(e.to_string()))
            }
        }
    }

    async fn setup_queues(&self) -> Result<(), RabbitMQError> {
        if let Some(channel) = &self.channel {
            // Declare exchange
            channel.exchange_declare(
                &self.config.exchange_name,
                lapin::ExchangeKind::Topic,
                Default::default(),
                Default::default(),
            ).await
            .map_err(|e| RabbitMQError::SetupError(e.to_string()))?;

            // Declare queues
            let queues = [
                &self.config.order_queue,
                &self.config.update_queue,
                &self.config.trade_queue,
                &self.config.market_data_queue,
                &self.config.alert_queue,
            ];

            for queue in &queues {
                channel.queue_declare(
                    queue,
                    Default::default(),
                    Default::default(),
                ).await
                .map_err(|e| RabbitMQError::SetupError(e.to_string()))?;

                // Bind queue to exchange
                channel.queue_bind(
                    queue,
                    &self.config.exchange_name,
                    queue,
                    Default::default(),
                    Default::default(),
                ).await
                .map_err(|e| RabbitMQError::SetupError(e.to_string()))?;
            }

            info!("✅ RabbitMQ queues and exchanges setup complete");
            Ok(())
        } else {
            Err(RabbitMQError::SetupError("No channel available".to_string()))
        }
    }

    /// Publish order submission message
    pub async fn publish_order_submitted(&self, order: &OrderResponse) -> Result<(), RabbitMQError> {
        let message = RabbitMQMessage::OrderSubmitted {
            order_id: order.id,
            user_id: Uuid::new_v4(), // This should come from the order context
            market: order.market.clone(),
            side: order.side.clone(),
            order_type: order.order_type.clone(),
            quantity: order.quantity,
            price: order.price,
            timestamp: order.created_at,
        };

        self.publish_message(&self.config.order_queue, &message).await
    }

    /// Publish order update message
    pub async fn publish_order_updated(&self, order: &OrderResponse) -> Result<(), RabbitMQError> {
        let message = RabbitMQMessage::OrderUpdated {
            order_id: order.id,
            status: order.status.clone(),
            filled_quantity: order.filled_quantity,
            remaining_quantity: order.remaining_quantity,
            average_price: order.average_price,
            timestamp: order.updated_at,
        };

        self.publish_message(&self.config.update_queue, &message).await
    }

    /// Publish trade execution message
    pub async fn publish_trade_executed(
        &self,
        trade_id: Uuid,
        market: &str,
        side: OrderSide,
        quantity: Decimal,
        price: Decimal,
        fee: Decimal,
    ) -> Result<(), RabbitMQError> {
        let message = RabbitMQMessage::TradeExecuted {
            trade_id,
            market: market.to_string(),
            side,
            quantity,
            price,
            fee,
            timestamp: Utc::now(),
        };

        self.publish_message(&self.config.trade_queue, &message).await
    }

    /// Publish market data update
    pub async fn publish_market_data_update(
        &self,
        market: &str,
        last_price: Decimal,
        volume: Decimal,
    ) -> Result<(), RabbitMQError> {
        let message = RabbitMQMessage::MarketDataUpdate {
            market: market.to_string(),
            last_price,
            volume,
            timestamp: Utc::now(),
        };

        self.publish_message(&self.config.market_data_queue, &message).await
    }

    /// Publish system alert
    pub async fn publish_system_alert(&self, level: &str, message: &str) -> Result<(), RabbitMQError> {
        let alert = RabbitMQMessage::SystemAlert {
            level: level.to_string(),
            message: message.to_string(),
            timestamp: Utc::now(),
        };

        self.publish_message(&self.config.alert_queue, &alert).await
    }

    /// Generic message publishing
    async fn publish_message(&self, routing_key: &str, message: &RabbitMQMessage) -> Result<(), RabbitMQError> {
        if !*self.is_connected.read().await {
            warn!("⚠️ RabbitMQ not connected, skipping message publish");
            return Ok(());
        }

        if let Some(channel) = &self.channel {
            let payload = serde_json::to_vec(message)
                .map_err(|e| RabbitMQError::SerializationError(e.to_string()))?;

            let start_time = std::time::Instant::now();
            
            channel.basic_publish(
                &self.config.exchange_name,
                routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default(),
            ).await
            .map_err(|e| RabbitMQError::PublishError(e.to_string()))?;

            let publish_time = start_time.elapsed().as_micros();
            debug!("📤 Message published to {} in {}μs", routing_key, publish_time);

            Ok(())
        } else {
            Err(RabbitMQError::PublishError("No channel available".to_string()))
        }
    }

    /// Check connection status
    pub async fn is_connected(&self) -> bool {
        *self.is_connected.read().await
    }

    /// Get connection statistics
    pub async fn get_stats(&self) -> RabbitMQStats {
        RabbitMQStats {
            is_connected: self.is_connected().await,
            config: self.config.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RabbitMQStats {
    pub is_connected: bool,
    pub config: RabbitMQConfig,
}

#[derive(Debug, thiserror::Error)]
pub enum RabbitMQError {
    #[error("Connection error: {0}")]
    ConnectionError(String),
    #[error("Setup error: {0}")]
    SetupError(String),
    #[error("Publish error: {0}")]
    PublishError(String),
    #[error("Serialization error: {0}")]
    SerializationError(String),
    #[error("Not connected")]
    NotConnected,
}

/// Global RabbitMQ integration instance
lazy_static::lazy_static! {
    pub static ref RABBITMQ_INTEGRATION: Arc<RwLock<Option<RabbitMQIntegration>>> = Arc::new(RwLock::new(None));
}

/// Initialize RabbitMQ integration
pub async fn init_rabbitmq_integration() -> Result<Arc<RwLock<Option<RabbitMQIntegration>>>, RabbitMQError> {
    let config = RabbitMQConfig::default();
    let mut integration = RabbitMQIntegration::new(config);
    
    match integration.connect().await {
        Ok(_) => {
            info!("✅ RabbitMQ Integration initialized successfully");
            let mut global_integration = RABBITMQ_INTEGRATION.write().await;
            *global_integration = Some(integration);
            Ok(RABBITMQ_INTEGRATION.clone())
        }
        Err(e) => {
            warn!("⚠️ RabbitMQ Integration failed to initialize: {}", e);
            Err(e)
        }
    }
}

/// Get RabbitMQ integration instance
pub async fn get_rabbitmq_integration() -> Option<RabbitMQIntegration> {
    // Since RabbitMQIntegration can't be cloned, we'll return None for now
    // In a real implementation, you'd want to use Arc<RabbitMQIntegration> instead
    None
}
