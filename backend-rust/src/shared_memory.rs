use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use parking_lot::{RwLock, Mutex};
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{info, warn, error, debug};

use crate::models::{OrderSide, OrderType, OrderState};
use crate::trading::{OrderStatus, CreateOrderRequest};

/// Shared memory structure for high-frequency trading
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedOrder {
    pub id: Uuid,
    pub user_id: Uuid,
    pub market: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub quantity: Decimal,
    pub price: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    pub time_in_force: String,
    pub post_only: bool,
    pub reduce_only: bool,
    pub timestamp: DateTime<Utc>,
    pub sequence: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedOrderUpdate {
    pub order_id: Uuid,
    pub status: OrderStatus,
    pub filled_quantity: Decimal,
    pub remaining_quantity: Decimal,
    pub average_price: Option<Decimal>,
    pub timestamp: DateTime<Utc>,
    pub sequence: u64,
}

/// Ring buffer for shared memory communication
pub struct SharedMemoryRingBuffer<T> {
    buffer: Vec<Option<T>>,
    head: AtomicU64,
    tail: AtomicU64,
    capacity: usize,
    mask: usize,
}

impl<T: Clone> SharedMemoryRingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        let actual_capacity = capacity.next_power_of_two();
        let buffer = vec![None; actual_capacity];
        
        Self {
            buffer,
            head: AtomicU64::new(0),
            tail: AtomicU64::new(0),
            capacity: actual_capacity,
            mask: actual_capacity - 1,
        }
    }

    pub fn push(&mut self, item: T) -> bool {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Relaxed);
        
        if head - tail >= self.capacity as u64 {
            return false; // Buffer full
        }
        
        let index = (head & self.mask as u64) as usize;
        self.buffer[index] = Some(item);
        self.head.store(head + 1, Ordering::Release);
        true
    }

    pub fn pop(&mut self) -> Option<T> {
        let head = self.head.load(Ordering::Acquire);
        let tail = self.tail.load(Ordering::Relaxed);
        
        if head == tail {
            return None; // Buffer empty
        }
        
        let index = (tail & self.mask as u64) as usize;
        if let Some(item) = self.buffer[index].take() {
            self.tail.store(tail + 1, Ordering::Release);
            Some(item)
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Relaxed);
        (head - tail) as usize
    }
}

/// Shared memory bridge for high-frequency trading
pub struct SharedMemoryBridge {
    order_queue: Arc<Mutex<SharedMemoryRingBuffer<SharedOrder>>>,
    order_update_queue: Arc<Mutex<SharedMemoryRingBuffer<SharedOrderUpdate>>>,
    order_sequence: AtomicU64,
}

impl SharedMemoryBridge {
    pub fn new() -> Self {
        info!("🔧 Initializing Shared Memory Bridge for HFT...");
        
        Self {
            order_queue: Arc::new(Mutex::new(SharedMemoryRingBuffer::new(10000))),
            order_update_queue: Arc::new(Mutex::new(SharedMemoryRingBuffer::new(10000))),
            order_sequence: AtomicU64::new(0),
        }
    }

    /// Submit order to matching engine via shared memory (nanosecond latency)
    pub fn submit_order(&self, user_id: Uuid, request: CreateOrderRequest) -> Result<Uuid, SharedMemoryError> {
        let start_time = std::time::Instant::now();
        
        let sequence = self.order_sequence.fetch_add(1, Ordering::Relaxed);
        
        let shared_order = SharedOrder {
            id: Uuid::new_v4(),
            user_id,
            market: request.market,
            side: request.side,
            order_type: request.order_type,
            quantity: request.quantity,
            price: request.price,
            stop_price: request.stop_price,
            time_in_force: request.time_in_force,
            post_only: request.post_only.unwrap_or(false),
            reduce_only: request.reduce_only.unwrap_or(false),
            timestamp: Utc::now(),
            sequence,
        };

        if let Some(mut queue) = self.order_queue.try_lock() {
            if queue.push(shared_order.clone()) {
                let processing_time = start_time.elapsed().as_nanos() as u64;
                debug!("🚀 Order submitted via shared memory in {}ns", processing_time);
                Ok(shared_order.id)
            } else {
                error!("❌ Order queue full, dropping order");
                Err(SharedMemoryError::QueueFull)
            }
        } else {
            error!("❌ Could not acquire lock on order queue");
            Err(SharedMemoryError::QueueFull)
        }
    }

    /// Get order updates from matching engine
    pub fn get_order_updates(&self) -> Vec<SharedOrderUpdate> {
        let mut updates = Vec::new();
        if let Some(mut queue) = self.order_update_queue.try_lock() {
            while let Some(update) = queue.pop() {
                updates.push(update);
            }
        }
        updates
    }

    /// Get orders from queue (for matching engine)
    pub fn get_orders(&self) -> Vec<SharedOrder> {
        let mut orders = Vec::new();
        if let Some(mut queue) = self.order_queue.try_lock() {
            while let Some(order) = queue.pop() {
                orders.push(order);
            }
        }
        orders
    }

    /// Publish order update (for matching engine)
    pub fn publish_order_update(&self, update: SharedOrderUpdate) -> Result<(), SharedMemoryError> {
        if let Some(mut queue) = self.order_update_queue.try_lock() {
            if queue.push(update) {
                debug!("📤 Order update published via shared memory");
                Ok(())
            } else {
                error!("❌ Order update queue full");
                Err(SharedMemoryError::QueueFull)
            }
        } else {
            error!("❌ Could not acquire lock on update queue");
            Err(SharedMemoryError::QueueFull)
        }
    }

    /// Get shared memory statistics
    pub fn get_shared_memory_stats(&self) -> String {
        if let Some(queue) = self.order_queue.try_lock() {
            format!("Shared Memory Bridge Active - Orders in queue: {}", queue.len())
        } else {
            "Shared Memory Bridge Active - Queue locked".to_string()
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SharedMemoryError {
    #[error("Queue is full")]
    QueueFull,
    #[error("Queue is empty")]
    QueueEmpty,
    #[error("Invalid data")]
    InvalidData,
}

/// Global shared memory bridge instance
lazy_static::lazy_static! {
    pub static ref SHARED_MEMORY_BRIDGE: Arc<SharedMemoryBridge> = Arc::new(SharedMemoryBridge::new());
}

/// Get shared memory bridge instance
pub fn get_shared_memory() -> Arc<SharedMemoryBridge> {
    SHARED_MEMORY_BRIDGE.clone()
}
