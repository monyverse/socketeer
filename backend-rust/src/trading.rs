use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{info, error, debug};
use rust_decimal::prelude::*;
use uuid::Uuid;
use chrono::Utc;

use crate::database::Database;
use crate::config::TradingConfig;
use crate::monitoring::Metrics;
use crate::models::{Order, OrderSide, OrderType, OrderState};
use crate::models::trade::Trade;

#[derive(Clone)]
pub struct TradingService {
    database: Database,
    config: TradingConfig,
    metrics: Arc<Metrics>,
    order_tx: mpsc::Sender<TradingMessage>,
}

#[derive(Debug)]
pub enum TradingMessage {
    CreateOrder(Order),
    CancelOrder { order_id: Uuid, user_id: Uuid },
    UpdateOrder { order_id: Uuid, updates: OrderUpdate },
}

#[derive(Debug)]
pub struct OrderUpdate {
    pub price: Option<rust_decimal::Decimal>,
    pub quantity: Option<rust_decimal::Decimal>,
}

impl TradingService {
    pub async fn new(
        database: Database,
        config: TradingConfig,
        metrics: Arc<Metrics>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (order_tx, order_rx) = mpsc::channel(10000);

        let service = Self {
            database,
            config,
            metrics,
            order_tx,
        };

        // Start order processing task
        let order_processor = OrderProcessor::new(order_rx);
        tokio::spawn(order_processor.run());

        Ok(service)
    }

    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Trading service started");

        // Keep the service running
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    }

    pub async fn create_order(&self, order: Order) -> Result<Uuid, TradingError> {
        // Validate order
        self.validate_order(&order)?;

        // Send to order processor
        self.order_tx
            .send(TradingMessage::CreateOrder(order.clone()))
            .await
            .map_err(|_| TradingError::ServiceUnavailable)?;

        self.metrics.increment_orders_created();
        Ok(order.base.id)
    }

    pub async fn cancel_order(&self, order_id: Uuid, user_id: Uuid) -> Result<(), TradingError> {
        self.order_tx
            .send(TradingMessage::CancelOrder { order_id, user_id })
            .await
            .map_err(|_| TradingError::ServiceUnavailable)?;

        self.metrics.increment_orders_cancelled();
        Ok(())
    }

    pub async fn update_order(&self, order_id: Uuid, updates: OrderUpdate) -> Result<(), TradingError> {
        self.order_tx
            .send(TradingMessage::UpdateOrder { order_id, updates })
            .await
            .map_err(|_| TradingError::ServiceUnavailable)?;

        self.metrics.increment_orders_processed();
        Ok(())
    }

    fn validate_order(&self, order: &Order) -> Result<(), TradingError> {
        if order.quantity <= rust_decimal::Decimal::ZERO {
            return Err(TradingError::InvalidOrder("Quantity must be positive".into()));
        }

        if order.quantity > rust_decimal::Decimal::from_f64(self.config.max_order_size).unwrap() {
            return Err(TradingError::InvalidOrder("Order size exceeds maximum".into()));
        }

        if order.quantity < rust_decimal::Decimal::from_f64(self.config.min_order_size).unwrap() {
            return Err(TradingError::InvalidOrder("Order size below minimum".into()));
        }

        if let OrderType::Limit = order.order_type {
            if order.price.is_none() {
                return Err(TradingError::InvalidOrder("Limit orders must have a price".into()));
            }
        }

        Ok(())
    }
}

struct OrderProcessor {
    rx: mpsc::Receiver<TradingMessage>,
}

impl OrderProcessor {
    fn new(rx: mpsc::Receiver<TradingMessage>) -> Self {
        Self { rx }
    }

    async fn run(mut self) {
        info!("Order processor started");

        while let Some(message) = self.rx.recv().await {
            match self.process_message(message).await {
                Ok(_) => debug!("Message processed successfully"),
                Err(e) => error!("Error processing message: {}", e),
            }
        }
    }

    async fn process_message(&self, message: TradingMessage) -> Result<(), TradingError> {
        match message {
            TradingMessage::CreateOrder(order) => {
                self.process_create_order(order).await?;
            }
            TradingMessage::CancelOrder { order_id, user_id } => {
                self.process_cancel_order(order_id, user_id).await?;
            }
            TradingMessage::UpdateOrder { order_id, updates } => {
                self.process_update_order(order_id, updates).await?;
            }
        }
        Ok(())
    }

    async fn process_create_order(&self, order: Order) -> Result<(), TradingError> {
        // TODO: Implement order creation logic
        // 1. Validate order
        // 2. Check user balance
        // 3. Send to matching engine
        // 4. Update database
        debug!("Processing create order: {}", order.base.id);
        Ok(())
    }

    async fn process_cancel_order(&self, order_id: Uuid, user_id: Uuid) -> Result<(), TradingError> {
        // TODO: Implement order cancellation logic
        // 1. Find order in database
        // 2. Validate user ownership
        // 3. Cancel in matching engine
        // 4. Update database
        debug!("Processing cancel order: {}", order_id);
        Ok(())
    }

    async fn process_update_order(&self, order_id: Uuid, updates: OrderUpdate) -> Result<(), TradingError> {
        // TODO: Implement order update logic
        // 1. Find order in database
        // 2. Validate updates
        // 3. Update in matching engine
        // 4. Update database
        debug!("Processing update order: {}", order_id);
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TradingError {
    #[error("Invalid order: {0}")]
    InvalidOrder(String),
    #[error("Insufficient balance")]
    InsufficientBalance,
    #[error("Order not found")]
    OrderNotFound,
    #[error("Order already filled")]
    OrderAlreadyFilled,
    #[error("Order already cancelled")]
    OrderAlreadyCancelled,
    #[error("Service unavailable")]
    ServiceUnavailable,
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}
