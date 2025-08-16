use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::Validate;
use crate::models::{BaseModel, Id, Timestamp, OrderSide, OrderType, OrderState, Decimal};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Validate)]
pub struct Order {
    #[serde(flatten)]
    pub base: BaseModel,
    
    pub user_id: Id,
    pub market_id: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub price: Option<Decimal>,
    pub quantity: Decimal,
    pub filled_quantity: Decimal,
    pub remaining_quantity: Decimal,
    pub state: OrderState,
    pub stop_price: Option<Decimal>,
    pub time_in_force: TimeInForce,
    pub post_only: bool,
    pub reduce_only: bool,
    pub iceberg: bool,
    pub iceberg_visible_quantity: Option<Decimal>,
    pub client_order_id: Option<String>,
    pub source: OrderSource,
    pub sequence: u64,
    pub maker_fee_rate: Decimal,
    pub taker_fee_rate: Decimal,
    pub total_fee: Decimal,
    pub fee_currency: String,
    pub locked_amount: Decimal,
    pub locked_currency: String,
    pub executed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_reason: Option<String>,
    pub cancelled_by: Option<Id>,
    pub updated_by: Option<Id>,
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "time_in_force", rename_all = "lowercase")]
pub enum TimeInForce {
    GoodTillCancel,
    ImmediateOrCancel,
    FillOrKill,
    GoodTillDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "order_source", rename_all = "lowercase")]
pub enum OrderSource {
    Web,
    Mobile,
    Api,
    Bot,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderRequest {
    pub market_id: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub price: Option<Decimal>,
    pub quantity: Decimal,
    pub stop_price: Option<Decimal>,
    pub time_in_force: Option<TimeInForce>,
    pub post_only: Option<bool>,
    pub reduce_only: Option<bool>,
    pub iceberg: Option<bool>,
    pub iceberg_visible_quantity: Option<Decimal>,
    pub client_order_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateOrderRequest {
    pub price: Option<Decimal>,
    pub quantity: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    pub time_in_force: Option<TimeInForce>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderResponse {
    pub id: Id,
    pub market_id: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub price: Option<Decimal>,
    pub quantity: Decimal,
    pub filled_quantity: Decimal,
    pub remaining_quantity: Decimal,
    pub state: OrderState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub trades: Vec<Trade>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: Id,
    pub order_id: Id,
    pub market_id: String,
    pub side: OrderSide,
    pub price: Decimal,
    pub quantity: Decimal,
    pub fee: Decimal,
    pub fee_currency: String,
    pub executed_at: Timestamp,
}

impl Order {
    pub fn new(
        user_id: Id,
        market_id: String,
        side: OrderSide,
        order_type: OrderType,
        price: Option<Decimal>,
        quantity: Decimal,
        time_in_force: TimeInForce,
    ) -> Self {
        Self {
            base: BaseModel {
                id: Id::new_v4(),
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            },
            user_id,
            market_id,
            side,
            order_type,
            price,
            quantity,
            filled_quantity: Decimal::ZERO,
            remaining_quantity: quantity,
            state: OrderState::Pending,
            stop_price: None,
            time_in_force,
            post_only: false,
            reduce_only: false,
            iceberg: false,
            iceberg_visible_quantity: None,
            client_order_id: None,
            source: OrderSource::Api,
            sequence: 0,
            maker_fee_rate: Decimal::ZERO,
            taker_fee_rate: Decimal::ZERO,
            total_fee: Decimal::ZERO,
            fee_currency: String::new(),
            locked_amount: Decimal::ZERO,
            locked_currency: String::new(),
            executed_at: None,
            cancelled_at: None,
            cancelled_reason: None,
            cancelled_by: None,
            updated_by: None,
            version: 1,
        }
    }

    pub fn is_filled(&self) -> bool {
        matches!(self.state, OrderState::Filled)
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self.state, OrderState::Cancelled)
    }

    pub fn is_active(&self) -> bool {
        matches!(self.state, OrderState::Open | OrderState::PartiallyFilled)
    }

    pub fn can_cancel(&self) -> bool {
        self.is_active()
    }

    pub fn fill_quantity(&mut self, quantity: Decimal) {
        self.filled_quantity += quantity;
        self.remaining_quantity -= quantity;
        
        if self.remaining_quantity <= Decimal::ZERO {
            self.state = OrderState::Filled;
            self.executed_at = Some(chrono::Utc::now());
        } else {
            self.state = OrderState::PartiallyFilled;
        }
        
        self.base.updated_at = chrono::Utc::now();
        self.version += 1;
    }

    pub fn cancel(&mut self, reason: Option<String>, cancelled_by: Option<Id>) {
        self.state = OrderState::Cancelled;
        self.cancelled_at = Some(chrono::Utc::now());
        self.cancelled_reason = reason;
        self.cancelled_by = cancelled_by;
        self.base.updated_at = chrono::Utc::now();
        self.version += 1;
    }

    pub fn update(&mut self, updates: UpdateOrderRequest, updated_by: Id) {
        if let Some(price) = updates.price {
            self.price = Some(price);
        }
        if let Some(quantity) = updates.quantity {
            self.quantity = quantity;
            self.remaining_quantity = quantity - self.filled_quantity;
        }
        if let Some(stop_price) = updates.stop_price {
            self.stop_price = Some(stop_price);
        }
        if let Some(time_in_force) = updates.time_in_force {
            self.time_in_force = time_in_force;
        }
        
        self.updated_by = Some(updated_by);
        self.base.updated_at = chrono::Utc::now();
        self.version += 1;
    }
}
