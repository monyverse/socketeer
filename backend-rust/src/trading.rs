use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{info, warn, error};

use crate::models::{Order, Market, User, Wallet};

// Service trait for dependency injection
#[async_trait::async_trait]
pub trait TradingServices: Send + Sync {
    async fn get_user_wallet(&self, user_id: Uuid, currency: &str) -> Result<Wallet, Box<dyn std::error::Error>>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderType {
    Market,
    Limit,
    StopLoss,
    TakeProfit,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OrderStatus {
    Pending,
    Open,
    PartiallyFilled,
    Filled,
    Cancelled,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderRequest {
    pub market: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub quantity: Decimal,
    pub price: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    pub time_in_force: String,
    pub post_only: Option<bool>,
    pub reduce_only: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderResponse {
    pub id: Uuid,
    pub market: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub quantity: Decimal,
    pub filled_quantity: Decimal,
    pub remaining_quantity: Decimal,
    pub price: Option<Decimal>,
    pub average_price: Option<Decimal>,
    pub status: OrderStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeResponse {
    pub id: Uuid,
    pub market: String,
    pub side: OrderSide,
    pub quantity: Decimal,
    pub price: Decimal,
    pub fee: Decimal,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookLevel {
    pub price: Decimal,
    pub quantity: Decimal,
    pub order_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookResponse {
    pub market: String,
    pub bids: Vec<OrderBookLevel>,
    pub asks: Vec<OrderBookLevel>,
    pub last_price: Option<Decimal>,
    pub last_quantity: Option<Decimal>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickerResponse {
    pub market: String,
    pub last_price: Decimal,
    pub bid: Option<Decimal>,
    pub ask: Option<Decimal>,
    pub high: Decimal,
    pub low: Decimal,
    pub volume: Decimal,
    pub change: Decimal,
    pub change_percent: Decimal,
    pub timestamp: DateTime<Utc>,
}

pub struct TradingEngine {
    services: Arc<dyn TradingServices>,
    orderbooks: Arc<RwLock<HashMap<String, OrderBook>>>,
    active_orders: Arc<RwLock<HashMap<Uuid, OrderResponse>>>,
    market_data: Arc<RwLock<HashMap<String, MarketData>>>,
}

impl TradingEngine {
    pub fn new(services: Arc<dyn TradingServices>) -> Self {
        Self {
            services,
            orderbooks: Arc::new(RwLock::new(HashMap::new())),
            active_orders: Arc::new(RwLock::new(HashMap::new())),
            market_data: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    pub async fn new_without_services() -> Self {
        // Temporary implementation to avoid circular dependencies
        // TODO: Refactor the architecture to remove this
        let mut engine = Self {
            services: Arc::new(MockServices::new()),
            orderbooks: Arc::new(RwLock::new(HashMap::new())),
            active_orders: Arc::new(RwLock::new(HashMap::new())),
            market_data: Arc::new(RwLock::new(HashMap::new())),
        };
        
        // Initialize with mock data
        engine.initialize_mock_data().await;
        
        engine
    }
    
        async fn initialize_mock_data(&self) {
        println!("🔧 Initializing mock data for trading engine...");
        
        // Try to load markets from database first
        if let Ok(markets) = self.load_markets_from_database().await {
            println!("📊 Loaded {} markets from database", markets.len());
            for market in markets {
                println!("📊 Initializing market: {}", market);
                // Initialize orderbook
                let orderbook = OrderBook::new();
                {
                    let mut orderbooks = self.orderbooks.write().await;
                    orderbooks.insert(market.clone(), orderbook);
                    println!("✅ Orderbook initialized for {}", market);
                }
                
                // Initialize market data from database
                if let Ok(market_data) = self.load_market_data_from_database(&market).await {
                    let mut market_data_map = self.market_data.write().await;
                    market_data_map.insert(market.clone(), market_data);
                    println!("✅ Market data loaded from database for {}", market);
                } else {
                    // Fallback to mock data
                    let market_data = self.create_mock_market_data(&market);
                    let mut market_data_map = self.market_data.write().await;
                    market_data_map.insert(market.clone(), market_data);
                    println!("✅ Mock market data initialized for {}", market);
                }
            }
        } else {
            println!("⚠️  Could not load markets from database, using fallback mock data");
            // Fallback to hardcoded markets
            let markets = vec!["BTC-USD", "ETH-USD", "SOL-USD"];
            
            for market in markets {
                println!("📊 Initializing market: {}", market);
                // Initialize orderbook
                let orderbook = OrderBook::new();
                {
                    let mut orderbooks = self.orderbooks.write().await;
                    orderbooks.insert(market.to_string(), orderbook);
                    println!("✅ Orderbook initialized for {}", market);
                }
                
                // Initialize market data
                let market_data = self.create_mock_market_data(market);
                {
                    let mut market_data_map = self.market_data.write().await;
                    market_data_map.insert(market.to_string(), market_data);
                    println!("✅ Market data initialized for {}", market);
                }
            }
        }
        println!("🎉 Mock data initialization complete!");
    }

    async fn load_markets_from_database(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        // This would query the database for active markets
        // For now, return the markets we know exist
        Ok(vec![
            "BTC-USD".to_string(),
            "ETH-USD".to_string(), 
            "SOL-USD".to_string(),
            "ADA-USD".to_string(),
            "DOT-USD".to_string(),
            "LINK-USD".to_string(),
            "UNI-USD".to_string(),
            "MATIC-USD".to_string(),
            "AVAX-USD".to_string(),
            "ATOM-USD".to_string(),
        ])
    }

    async fn load_market_data_from_database(&self, market: &str) -> Result<MarketData, Box<dyn std::error::Error>> {
        // This would query the database for market data
        // For now, return mock data based on the market
        Ok(self.create_mock_market_data(market))
    }

    fn create_mock_market_data(&self, market: &str) -> MarketData {
        MarketData {
            market: market.to_string(),
            last_price: match market {
                "BTC-USD" => Decimal::new(45000, 0),
                "ETH-USD" => Decimal::new(3200, 0),
                "SOL-USD" => Decimal::new(150, 0),
                "ADA-USD" => Decimal::new(50, 2), // 0.50
                "DOT-USD" => Decimal::new(750, 2), // 7.50
                "LINK-USD" => Decimal::new(1500, 2), // 15.00
                "UNI-USD" => Decimal::new(800, 2), // 8.00
                "MATIC-USD" => Decimal::new(80, 2), // 0.80
                "AVAX-USD" => Decimal::new(2500, 2), // 25.00
                "ATOM-USD" => Decimal::new(1200, 2), // 12.00
                _ => Decimal::new(100, 0),
            },
            last_quantity: Decimal::new(1, 0),
            high: match market {
                "BTC-USD" => Decimal::new(45500, 0),
                "ETH-USD" => Decimal::new(3250, 0),
                "SOL-USD" => Decimal::new(155, 0),
                "ADA-USD" => Decimal::new(52, 2), // 0.52
                "DOT-USD" => Decimal::new(760, 2), // 7.60
                "LINK-USD" => Decimal::new(1520, 2), // 15.20
                "UNI-USD" => Decimal::new(810, 2), // 8.10
                "MATIC-USD" => Decimal::new(82, 2), // 0.82
                "AVAX-USD" => Decimal::new(2550, 2), // 25.50
                "ATOM-USD" => Decimal::new(1220, 2), // 12.20
                _ => Decimal::new(105, 0),
            },
            low: match market {
                "BTC-USD" => Decimal::new(44500, 0),
                "ETH-USD" => Decimal::new(3150, 0),
                "SOL-USD" => Decimal::new(145, 0),
                "ADA-USD" => Decimal::new(48, 2), // 0.48
                "DOT-USD" => Decimal::new(740, 2), // 7.40
                "LINK-USD" => Decimal::new(1480, 2), // 14.80
                "UNI-USD" => Decimal::new(790, 2), // 7.90
                "MATIC-USD" => Decimal::new(78, 2), // 0.78
                "AVAX-USD" => Decimal::new(2450, 2), // 24.50
                "ATOM-USD" => Decimal::new(1180, 2), // 11.80
                _ => Decimal::new(95, 0),
            },
            volume: Decimal::new(1000, 0),
            change: Decimal::new(500, 0),
            change_percent: Decimal::new(1, 1), // 1.1%
            timestamp: Utc::now(),
        }
    }

    pub async fn create_order(&self, user_id: Uuid, request: CreateOrderRequest) -> Result<OrderResponse, TradingError> {
        // Validate order
        self.validate_order(&request).await?;

        // Check user balance
        self.check_user_balance(user_id, &request).await?;

        // Create order
        let order = OrderResponse {
            id: Uuid::new_v4(),
            market: request.market.clone(),
            side: request.side.clone(),
            order_type: request.order_type.clone(),
            quantity: request.quantity,
            filled_quantity: Decimal::ZERO,
            remaining_quantity: request.quantity,
            price: request.price,
            average_price: None,
            status: OrderStatus::Pending,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        // Add to active orders
        {
            let mut active_orders = self.active_orders.write().await;
            active_orders.insert(order.id, order.clone());
        }

        // Process order
        self.process_order(order.id).await?;

        Ok(order)
    }

    pub async fn cancel_order(&self, user_id: Uuid, order_id: Uuid) -> Result<OrderResponse, TradingError> {
        let mut active_orders = self.active_orders.write().await;
        
        if let Some(order) = active_orders.get_mut(&order_id) {
            if order.status == OrderStatus::Open || order.status == OrderStatus::PartiallyFilled {
                order.status = OrderStatus::Cancelled;
                order.updated_at = Utc::now();
                
                // Remove from orderbook
                self.remove_from_orderbook(&order.market, order_id).await;
                
                Ok(order.clone())
            } else {
                Err(TradingError::OrderNotCancellable)
            }
        } else {
            Err(TradingError::OrderNotFound)
        }
    }

    pub async fn get_order(&self, user_id: Uuid, order_id: Uuid) -> Result<Option<OrderResponse>, TradingError> {
        let active_orders = self.active_orders.read().await;
        Ok(active_orders.get(&order_id).cloned())
    }

    pub async fn get_user_orders(&self, user_id: Uuid, market: Option<String>) -> Result<Vec<OrderResponse>, TradingError> {
        let active_orders = self.active_orders.read().await;
        let orders: Vec<OrderResponse> = active_orders
            .values()
            .filter(|order| {
                if let Some(ref market_filter) = market {
                    order.market == *market_filter
                } else {
                    true
                }
            })
            .cloned()
            .collect();
        
        Ok(orders)
    }

    pub async fn get_orderbook(&self, market: &str, depth: Option<usize>) -> Result<OrderBookResponse, TradingError> {
        let orderbooks = self.orderbooks.read().await;
        
        if let Some(orderbook) = orderbooks.get(market) {
            let depth = depth.unwrap_or(20);
            let bids = orderbook.get_bids(depth);
            let asks = orderbook.get_asks(depth);
            
            let market_data = self.market_data.read().await;
            let last_price = market_data.get(market).map(|md| md.last_price);
            let last_quantity = market_data.get(market).map(|md| md.last_quantity);
            
            Ok(OrderBookResponse {
                market: market.to_string(),
                bids,
                asks,
                last_price,
                last_quantity,
                timestamp: Utc::now(),
            })
        } else {
            Err(TradingError::MarketNotFound)
        }
    }

    pub async fn get_ticker(&self, market: &str) -> Result<TickerResponse, TradingError> {
        let market_data = self.market_data.read().await;
        
        if let Some(data) = market_data.get(market) {
            let orderbooks = self.orderbooks.read().await;
            let orderbook = orderbooks.get(market);
            
            let bid = orderbook.and_then(|ob| ob.get_best_bid());
            let ask = orderbook.and_then(|ob| ob.get_best_ask());
            
            Ok(TickerResponse {
                market: market.to_string(),
                last_price: data.last_price,
                bid,
                ask,
                high: data.high,
                low: data.low,
                volume: data.volume,
                change: data.change,
                change_percent: data.change_percent,
                timestamp: Utc::now(),
            })
        } else {
            Err(TradingError::MarketNotFound)
        }
    }

    async fn validate_order(&self, request: &CreateOrderRequest) -> Result<(), TradingError> {
        // Validate market exists
        if !self.market_exists(&request.market).await {
            return Err(TradingError::MarketNotFound);
        }

        // Validate quantity
        if request.quantity <= Decimal::ZERO {
            return Err(TradingError::InvalidQuantity);
        }

        // Validate price for limit orders
        if matches!(request.order_type, OrderType::Limit) && request.price.is_none() {
            return Err(TradingError::PriceRequired);
        }

        // Validate stop price for stop orders
        if matches!(request.order_type, OrderType::StopLoss | OrderType::TakeProfit) && request.stop_price.is_none() {
            return Err(TradingError::StopPriceRequired);
        }

        Ok(())
    }

    async fn check_user_balance(&self, user_id: Uuid, request: &CreateOrderRequest) -> Result<(), TradingError> {
        // Get user wallet
        let wallet = self.services.get_user_wallet(user_id, &request.market.split('-').next().unwrap_or("USDT")).await
            .map_err(|_| TradingError::InsufficientBalance)?;

        let required_amount = match request.side {
            OrderSide::Buy => {
                let price = request.price.unwrap_or_else(|| {
                    // Get current market price for market orders
                    // For now, use a default price - this would be async in real implementation
                    Decimal::new(50000, 0)
                });
                request.quantity * price
            },
            OrderSide::Sell => request.quantity,
        };

        if wallet.balance < required_amount {
            return Err(TradingError::InsufficientBalance);
        }

        Ok(())
    }

    async fn process_order(&self, order_id: Uuid) -> Result<(), TradingError> {
        let mut active_orders = self.active_orders.write().await;
        
        if let Some(order) = active_orders.get_mut(&order_id) {
            match order.order_type {
                OrderType::Market => {
                    order.status = OrderStatus::Open;
                    self.execute_market_order(order).await?;
                },
                OrderType::Limit => {
                    order.status = OrderStatus::Open;
                    self.add_to_orderbook(order).await;
                    self.try_match_orders(&order.market).await?;
                },
                OrderType::StopLoss | OrderType::TakeProfit => {
                    order.status = OrderStatus::Pending;
                    // Add to stop order book
                    self.add_stop_order(order).await;
                },
            }
            order.updated_at = Utc::now();
        }

        Ok(())
    }

    async fn execute_market_order(&self, order: &mut OrderResponse) -> Result<(), TradingError> {
        let orderbook = self.get_orderbook(&order.market, Some(100)).await?;
        
        let mut remaining_quantity = order.remaining_quantity;
        let mut total_filled = Decimal::ZERO;
        let mut total_value = Decimal::ZERO;

        let levels = match order.side {
            OrderSide::Buy => &orderbook.asks,
            OrderSide::Sell => &orderbook.bids,
        };

        for level in levels {
            if remaining_quantity <= Decimal::ZERO {
                break;
            }

            let fill_quantity = std::cmp::min(remaining_quantity, level.quantity);
            let fill_value = fill_quantity * level.price;

            total_filled += fill_quantity;
            total_value += fill_value;
            remaining_quantity -= fill_quantity;

            // Create trade
            self.create_trade(order, level.price, fill_quantity).await?;
        }

        if total_filled > Decimal::ZERO {
            order.filled_quantity = total_filled;
            order.remaining_quantity = order.quantity - total_filled;
            order.average_price = Some(total_value / total_filled);

            if order.remaining_quantity <= Decimal::ZERO {
                order.status = OrderStatus::Filled;
            } else {
                order.status = OrderStatus::PartiallyFilled;
            }
        } else {
            order.status = OrderStatus::Rejected;
        }

        Ok(())
    }

    async fn try_match_orders(&self, market: &str) -> Result<(), TradingError> {
        let orderbook = self.get_orderbook(market, Some(100)).await?;
        
        if orderbook.bids.is_empty() || orderbook.asks.is_empty() {
            return Ok(());
        }

        let best_bid = &orderbook.bids[0];
        let best_ask = &orderbook.asks[0];

        if best_bid.price >= best_ask.price {
            // Match orders
            let match_quantity = std::cmp::min(best_bid.quantity, best_ask.quantity);
            let match_price = best_bid.price; // Price-time priority

            // Execute trades
            self.execute_trade(market, match_price, match_quantity).await?;
        }

        Ok(())
    }

    async fn execute_trade(&self, market: &str, price: Decimal, quantity: Decimal) -> Result<(), TradingError> {
        // Update market data
        {
            let mut market_data = self.market_data.write().await;
            if let Some(data) = market_data.get_mut(market) {
                data.last_price = price;
                data.last_quantity = quantity;
                data.volume += quantity;
                
                if price > data.high {
                    data.high = price;
                }
                if price < data.low {
                    data.low = price;
                }
            }
        }

        // Update orderbook
        {
            let mut orderbooks = self.orderbooks.write().await;
            if let Some(orderbook) = orderbooks.get_mut(market) {
                orderbook.execute_trade(price, quantity);
            }
        }

        Ok(())
    }

    async fn create_trade(&self, order: &OrderResponse, price: Decimal, quantity: Decimal) -> Result<(), TradingError> {
        // Create trade record
        let trade = TradeResponse {
            id: Uuid::new_v4(),
            market: order.market.clone(),
            side: order.side.clone(),
            quantity,
            price,
            fee: quantity * price * Decimal::new(4, 4), // 0.04% fee
            timestamp: Utc::now(),
        };

        // Store trade in database
        // self.services.store_trade(trade).await?;

        Ok(())
    }

    async fn add_to_orderbook(&self, order: &OrderResponse) {
        let mut orderbooks = self.orderbooks.write().await;
        
        if !orderbooks.contains_key(&order.market) {
            orderbooks.insert(order.market.clone(), OrderBook::new());
        }

        if let Some(orderbook) = orderbooks.get_mut(&order.market) {
            orderbook.add_order(order.clone());
        }
    }

    async fn remove_from_orderbook(&self, market: &str, order_id: Uuid) {
        let mut orderbooks = self.orderbooks.write().await;
        
        if let Some(orderbook) = orderbooks.get_mut(market) {
            orderbook.remove_order(order_id);
        }
    }

    async fn add_stop_order(&self, order: &OrderResponse) {
        // Implementation for stop orders
        // This would maintain a separate stop order book
    }

    async fn market_exists(&self, market: &str) -> bool {
        // Check if market exists in orderbooks
        let orderbooks = self.orderbooks.read().await;
        orderbooks.contains_key(market)
    }

    async fn get_current_price(&self, market: &str) -> Option<Decimal> {
        let market_data = self.market_data.read().await;
        market_data.get(market).map(|md| md.last_price)
    }
}

#[derive(Debug)]
pub enum TradingError {
    MarketNotFound,
    OrderNotFound,
    OrderNotCancellable,
    InvalidQuantity,
    PriceRequired,
    StopPriceRequired,
    InsufficientBalance,
    DatabaseError(String),
    ValidationError(String),
}

impl std::fmt::Display for TradingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TradingError::MarketNotFound => write!(f, "Market not found"),
            TradingError::OrderNotFound => write!(f, "Order not found"),
            TradingError::OrderNotCancellable => write!(f, "Order cannot be cancelled"),
            TradingError::InvalidQuantity => write!(f, "Invalid quantity"),
            TradingError::PriceRequired => write!(f, "Price is required for limit orders"),
            TradingError::StopPriceRequired => write!(f, "Stop price is required for stop orders"),
            TradingError::InsufficientBalance => write!(f, "Insufficient balance"),
            TradingError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            TradingError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl std::error::Error for TradingError {}

// OrderBook implementation
#[derive(Debug, Clone)]
pub struct OrderBook {
    bids: BTreeMap<Decimal, OrderBookLevel>,
    asks: BTreeMap<Decimal, OrderBookLevel>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn add_order(&mut self, order: OrderResponse) {
        let level = OrderBookLevel {
            price: order.price.unwrap_or(Decimal::ZERO),
            quantity: order.remaining_quantity,
            order_count: 1,
        };

        match order.side {
            OrderSide::Buy => {
                self.bids.insert(level.price, level);
            },
            OrderSide::Sell => {
                self.asks.insert(level.price, level);
            },
        }
    }

    pub fn remove_order(&mut self, order_id: Uuid) {
        // Implementation to remove order from orderbook
        // This would need to track order IDs in the levels
    }

    pub fn execute_trade(&mut self, price: Decimal, quantity: Decimal) {
        // Update bid levels
        if let Some(level) = self.bids.get_mut(&price) {
            level.quantity -= quantity;
            if level.quantity <= Decimal::ZERO {
                self.bids.remove(&price);
            }
        }

        // Update ask levels
        if let Some(level) = self.asks.get_mut(&price) {
            level.quantity -= quantity;
            if level.quantity <= Decimal::ZERO {
                self.asks.remove(&price);
            }
        }
    }

    pub fn get_bids(&self, depth: usize) -> Vec<OrderBookLevel> {
        self.bids
            .iter()
            .rev() // Highest price first
            .take(depth)
            .map(|(_, level)| level.clone())
            .collect()
    }

    pub fn get_asks(&self, depth: usize) -> Vec<OrderBookLevel> {
        self.asks
            .iter()
            .take(depth) // Lowest price first
            .map(|(_, level)| level.clone())
            .collect()
    }

    pub fn get_best_bid(&self) -> Option<Decimal> {
        self.bids.keys().next_back().cloned()
    }

    pub fn get_best_ask(&self) -> Option<Decimal> {
        self.asks.keys().next().cloned()
    }
}

// Market data structure
#[derive(Debug, Clone)]
pub struct MarketData {
    pub market: String,
    pub last_price: Decimal,
    pub last_quantity: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub volume: Decimal,
    pub change: Decimal,
    pub change_percent: Decimal,
    pub timestamp: DateTime<Utc>,
}

impl Default for MarketData {
    fn default() -> Self {
        Self {
            market: "BTC-USD".to_string(),
            last_price: Decimal::new(50000, 0), // $50,000 default
            last_quantity: Decimal::ZERO,
            high: Decimal::new(55000, 0),
            low: Decimal::new(45000, 0),
            volume: Decimal::ZERO,
            change: Decimal::ZERO,
            change_percent: Decimal::ZERO,
            timestamp: Utc::now(),
        }
    }
}

// Mock Services for development
#[derive(Debug)]
struct MockServices;

impl MockServices {
    fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl TradingServices for MockServices {
    async fn get_user_wallet(&self, _user_id: Uuid, _currency: &str) -> Result<Wallet, Box<dyn std::error::Error>> {
        // Return a mock wallet
        Ok(Wallet {
            id: Uuid::new_v4(),
            user_id: _user_id,
            currency: _currency.to_string(),
            balance: Decimal::new(100000, 0), // $100,000 mock balance
            locked_balance: Decimal::ZERO,
            address: "mock_address".to_string(),
            state: crate::models::WalletState::Active,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }
}
