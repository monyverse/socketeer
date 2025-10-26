use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct MockDataService {
    markets: HashMap<String, MarketData>,
    orders: Arc<Mutex<HashMap<String, OrderData>>>,
    accounts: HashMap<String, AccountData>,
    trades: Vec<TradeData>,
    users: HashMap<String, UserData>,
    api_keys: HashMap<String, ApiKeyData>,
}

#[derive(Clone)]
pub struct MarketData {
    pub symbol: String,
    pub name: String,
    pub base_currency: String,
    pub quote_currency: String,
    pub min_order_size: String,
    pub max_order_size: String,
    pub price_increment: String,
    pub size_increment: String,
    pub status: String,
}

#[derive(Clone)]
pub struct OrderData {
    pub id: String,
    pub user_id: String,
    pub market: String,
    pub side: String,
    pub order_type: String,
    pub size: String,
    pub price: String,
    pub filled_size: String,
    pub remaining_size: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct AccountData {
    pub currency: String,
    pub balance: String,
    pub locked: String,
    pub available: String,
}

#[derive(Clone)]
pub struct TradeData {
    pub id: String,
    pub market: String,
    pub side: String,
    pub size: String,
    pub price: String,
    pub fee: String,
    pub fee_currency: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct UserData {
    pub id: String,
    pub email: String,
    pub username: String,
    pub risk_level: String,
    pub permissions: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct ApiKeyData {
    pub id: String,
    pub name: String,
    pub key: String,
    pub permissions: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub last_used: Option<DateTime<Utc>>,
}

// Demo data structures for loading from JSON
#[derive(Deserialize, Clone)]
pub struct DemoMarket {
    pub id: String,
    pub name: String,
    pub base_unit: String,
    pub quote_unit: String,
    pub base_currency: String,
    pub quote_currency: String,
    pub min_amount: String,
    pub min_price: String,
    pub max_price: String,
    pub state: String,
}

#[derive(Deserialize, Clone)]
pub struct DemoAccount {
    pub currency: String,
    pub balance: String,
    pub locked: String,
    pub available: String,
}

#[derive(Deserialize, Clone)]
pub struct DemoOrder {
    pub id: String,
    pub market: String,
    pub side: String,
    pub ord_type: String,
    pub origin_volume: String,
    pub price: String,
    pub executed_volume: String,
    pub remaining_volume: String,
    pub state: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Deserialize, Clone)]
pub struct DemoTrade {
    pub id: String,
    pub market: String,
    pub side: String,
    pub amount: String,
    pub price: String,
    pub fee: String,
    pub fee_currency: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct DemoData {
    pub markets: Vec<DemoMarket>,
    pub accounts: Vec<DemoAccount>,
    pub orders: Vec<DemoOrder>,
    pub trades: Vec<DemoTrade>,
}

impl MockDataService {
    fn load_demo_data() -> Result<DemoData, Box<dyn std::error::Error>> {
        let demo_data_path = "demo_data.json";
        let content = std::fs::read_to_string(demo_data_path)?;
        let demo_data: DemoData = serde_json::from_str(&content)?;
        Ok(demo_data)
    }

    pub fn new() -> Self {
        let mut markets = HashMap::new();
        let mut orders = HashMap::new();
        let mut accounts = HashMap::new();
        let mut trades = Vec::new();
        let mut users = HashMap::new();
        let mut api_keys = HashMap::new();
        
        // Try to load comprehensive demo data
        if let Ok(demo_data) = Self::load_demo_data() {
            println!("📊 Loading comprehensive demo data...");
            
            // Load markets
            for market in demo_data.markets {
                markets.insert(market.id.clone(), MarketData {
                    symbol: market.id.clone(),
                    name: market.name,
                    base_currency: market.base_currency,
                    quote_currency: market.quote_currency,
                    min_order_size: market.min_amount,
                    max_order_size: "1000000.00".to_string(),
                    price_increment: "0.01".to_string(),
                    size_increment: "0.00000001".to_string(),
                    status: market.state,
                });
            }
            
            // Load accounts
            for account in demo_data.accounts {
                accounts.insert(account.currency.clone(), AccountData {
                    currency: account.currency,
                    balance: account.balance,
                    locked: account.locked,
                    available: account.available,
                });
            }
            
            // Load orders
            for order in demo_data.orders {
                orders.insert(order.id.clone(), OrderData {
                    id: order.id,
                    user_id: "admin@orbisigner.io".to_string(),
                    market: order.market,
                    side: order.side,
                    order_type: order.ord_type,
                    size: order.origin_volume,
                    price: order.price,
                    filled_size: order.executed_volume,
                    remaining_size: order.remaining_volume,
                    status: order.state,
                    created_at: chrono::DateTime::parse_from_rfc3339(&order.created_at)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&order.updated_at)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                });
            }
            
            // Load trades
            for trade in demo_data.trades {
                trades.push(TradeData {
                    id: trade.id,
                    market: trade.market,
                    side: trade.side,
                    size: trade.amount,
                    price: trade.price,
                    fee: trade.fee,
                    fee_currency: trade.fee_currency,
                    created_at: chrono::DateTime::parse_from_rfc3339(&trade.created_at)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                });
            }
            
            println!("✅ Loaded {} markets, {} accounts, {} orders, {} trades", 
                markets.len(), accounts.len(), orders.len(), trades.len());
        } else {
            println!("⚠️ Could not load demo data, using default data");
            
            // Initialize sample markets
            markets.insert("BTC-USD".to_string(), MarketData {
                symbol: "BTC-USD".to_string(),
                name: "Bitcoin / US Dollar".to_string(),
                base_currency: "BTC".to_string(),
                quote_currency: "USD".to_string(),
                min_order_size: "0.001".to_string(),
                max_order_size: "1000".to_string(),
                price_increment: "0.01".to_string(),
                size_increment: "0.001".to_string(),
                status: "online".to_string(),
            });

            markets.insert("ETH-USD".to_string(), MarketData {
                symbol: "ETH-USD".to_string(),
                name: "Ethereum / US Dollar".to_string(),
                base_currency: "ETH".to_string(),
                quote_currency: "USD".to_string(),
                min_order_size: "0.01".to_string(),
                max_order_size: "10000".to_string(),
                price_increment: "0.01".to_string(),
                size_increment: "0.01".to_string(),
                status: "online".to_string(),
            });

            markets.insert("SOL-USD".to_string(), MarketData {
                symbol: "SOL-USD".to_string(),
                name: "Solana / US Dollar".to_string(),
                base_currency: "SOL".to_string(),
                quote_currency: "USD".to_string(),
                min_order_size: "0.1".to_string(),
                max_order_size: "50000".to_string(),
                price_increment: "0.01".to_string(),
                size_increment: "0.1".to_string(),
                status: "online".to_string(),
            });

            // Initialize sample orders
            orders.insert("ord_001".to_string(), OrderData {
                id: "ord_001".to_string(),
                user_id: "user_123".to_string(),
                market: "BTC-USD".to_string(),
                side: "buy".to_string(),
                order_type: "limit".to_string(),
                size: "0.5".to_string(),
                price: "45000.00".to_string(),
                filled_size: "0.3".to_string(),
                remaining_size: "0.2".to_string(),
                status: "partial".to_string(),
                created_at: Utc::now() - chrono::Duration::hours(2),
                updated_at: Utc::now() - chrono::Duration::minutes(30),
            });

            orders.insert("ord_002".to_string(), OrderData {
                id: "ord_002".to_string(),
                user_id: "user_123".to_string(),
                market: "ETH-USD".to_string(),
                side: "sell".to_string(),
                order_type: "market".to_string(),
                size: "2.0".to_string(),
                price: "0.00".to_string(),
                filled_size: "2.0".to_string(),
                remaining_size: "0.0".to_string(),
                status: "filled".to_string(),
                created_at: Utc::now() - chrono::Duration::hours(1),
                updated_at: Utc::now() - chrono::Duration::minutes(15),
            });

            // Initialize sample accounts
            accounts.insert("USD".to_string(), AccountData {
                currency: "USD".to_string(),
                balance: "25000.00".to_string(),
                locked: "9000.00".to_string(),
                available: "16000.00".to_string(),
            });

            accounts.insert("BTC".to_string(), AccountData {
                currency: "BTC".to_string(),
                balance: "1.25".to_string(),
                locked: "0.2".to_string(),
                available: "1.05".to_string(),
            });

            accounts.insert("ETH".to_string(), AccountData {
                currency: "ETH".to_string(),
                balance: "15.5".to_string(),
                locked: "0.0".to_string(),
                available: "15.5".to_string(),
            });

            // Initialize sample trades
            trades.push(TradeData {
                id: "trd_001".to_string(),
                market: "BTC-USD".to_string(),
                side: "buy".to_string(),
                size: "0.3".to_string(),
                price: "45000.00".to_string(),
                fee: "13.50".to_string(),
                fee_currency: "USD".to_string(),
                created_at: Utc::now() - chrono::Duration::minutes(30),
            });

            trades.push(TradeData {
                id: "trd_002".to_string(),
                market: "ETH-USD".to_string(),
                side: "sell".to_string(),
                size: "2.0".to_string(),
                price: "3200.00".to_string(),
                fee: "6.40".to_string(),
                fee_currency: "USD".to_string(),
                created_at: Utc::now() - chrono::Duration::minutes(15),
            });

            // Initialize sample users
            users.insert("user_123".to_string(), UserData {
                id: "user_123".to_string(),
                email: "trader@example.com".to_string(),
                username: "crypto_trader".to_string(),
                risk_level: "moderate".to_string(),
                permissions: vec!["trade".to_string(), "withdraw".to_string(), "api_access".to_string()],
                created_at: Utc::now() - chrono::Duration::days(30),
        });

        // Initialize sample API keys
        api_keys.insert("key_001".to_string(), ApiKeyData {
            id: "key_001".to_string(),
            name: "Trading Bot Key".to_string(),
            key: "orb_sk_test_1234567890abcdef".to_string(),
            permissions: vec!["read".to_string(), "trade".to_string()],
            created_at: Utc::now() - chrono::Duration::days(7),
            last_used: Some(Utc::now() - chrono::Duration::hours(2)),
        });

        Self {
            markets,
            orders: Arc::new(Mutex::new(orders)),
            accounts,
            trades,
            users,
            api_keys,
        }
    }

    pub fn get_markets(&self) -> Vec<serde_json::Value> {
        self.markets.values().map(|market| {
            json!({
                "symbol": market.symbol,
                "name": market.name,
                "base_currency": market.base_currency,
                "quote_currency": market.quote_currency,
                "min_order_size": market.min_order_size,
                "max_order_size": market.max_order_size,
                "price_increment": market.price_increment,
                "size_increment": market.size_increment,
                "status": market.status
            })
        }).collect()
    }

    pub fn get_orderbook(&self, market: &str) -> serde_json::Value {
        // Generate mock orderbook data
        let bids = vec![
            json!({"price": "44950.00", "size": "0.5"}),
            json!({"price": "44900.00", "size": "1.2"}),
            json!({"price": "44850.00", "size": "0.8"}),
            json!({"price": "44800.00", "size": "2.1"}),
            json!({"price": "44750.00", "size": "1.5"}),
        ];

        let asks = vec![
            json!({"price": "45000.00", "size": "0.3"}),
            json!({"price": "45050.00", "size": "0.7"}),
            json!({"price": "45100.00", "size": "1.0"}),
            json!({"price": "45150.00", "size": "0.9"}),
            json!({"price": "45200.00", "size": "1.3"}),
        ];

        json!({
            "market": market,
            "bids": bids,
            "asks": asks,
            "timestamp": Utc::now()
        })
    }

    pub fn get_ticker(&self, market: &str) -> serde_json::Value {
        let base_prices = match market {
            "BTC-USD" => 45000.0,
            "ETH-USD" => 3200.0,
            "SOL-USD" => 150.0,
            _ => 100.0,
        };

        let price_change = (Utc::now().timestamp() % 1000) as f64 / 1000.0 - 0.5;
        let current_price = base_prices + (price_change * 1000.0);
        let volume = (Utc::now().timestamp() % 1000) as f64 * 10.0;

        json!({
            "market": market,
            "last_price": format!("{:.2}", current_price),
            "volume": format!("{:.2}", volume),
            "high": format!("{:.2}", base_prices + 500.0),
            "low": format!("{:.2}", base_prices - 500.0),
            "change": format!("{:.2}", price_change * 100.0),
            "change_percent": format!("{:.2}", (price_change * 100.0) / base_prices * 100.0),
            "timestamp": Utc::now()
        })
    }

    pub fn get_trades(&self, market: &str) -> Vec<serde_json::Value> {
        // Generate mock trade data
        let base_prices = match market {
            "BTC-USD" => 45000.0,
            "ETH-USD" => 3200.0,
            "SOL-USD" => 150.0,
            _ => 100.0,
        };

        let mut trades = Vec::new();
        for i in 0..10 {
            let price_change = (i as f64 * 0.1) - 0.5;
            let price = base_prices + (price_change * 100.0);
            let size = 0.1 + (i as f64 * 0.05);
            let side = if i % 2 == 0 { "buy" } else { "sell" };

            trades.push(json!({
                "id": format!("trd_{}", i + 1),
                "market": market,
                "side": side,
                "size": format!("{:.3}", size),
                "price": format!("{:.2}", price),
                "timestamp": Utc::now() - chrono::Duration::minutes(i as i64)
            }));
        }

        trades
    }

    pub fn get_orders(&self, user_id: &str) -> Vec<serde_json::Value> {
        self.orders.lock().unwrap().values()
            .filter(|order| order.user_id == user_id)
            .map(|order| {
                json!({
                    "id": order.id,
                    "market": order.market,
                    "side": order.side,
                    "order_type": order.order_type,
                    "size": order.size,
                    "price": order.price,
                    "filled_size": order.filled_size,
                    "remaining_size": order.remaining_size,
                    "status": order.status,
                    "created_at": order.created_at,
                    "updated_at": order.updated_at
                })
            })
            .collect()
    }

    pub fn get_user_trades(&self, user_id: &str) -> Vec<serde_json::Value> {
        self.trades.iter()
            .map(|trade| {
                json!({
                    "id": trade.id,
                    "market": trade.market,
                    "side": trade.side,
                    "size": trade.size,
                    "price": trade.price,
                    "fee": trade.fee,
                    "fee_currency": trade.fee_currency,
                    "created_at": trade.created_at
                })
            })
            .collect()
    }

    pub fn get_accounts(&self) -> Vec<serde_json::Value> {
        self.accounts.values().map(|account| {
            json!({
                "currency": account.currency,
                "balance": account.balance,
                "locked": account.locked,
                "available": account.available
            })
        }).collect()
    }

    pub fn get_balance(&self, currency: &str) -> Option<serde_json::Value> {
        self.accounts.get(currency).map(|account| {
            json!({
                "currency": account.currency,
                "balance": account.balance,
                "locked": account.locked,
                "available": account.available
            })
        })
    }

    pub fn get_deposits(&self, currency: &str) -> Vec<serde_json::Value> {
        // Generate mock deposit history
        vec![
            json!({
                "id": "dep_001",
                "currency": currency,
                "amount": "10000.00",
                "status": "completed",
                "created_at": Utc::now() - chrono::Duration::days(7)
            }),
            json!({
                "id": "dep_002",
                "currency": currency,
                "amount": "5000.00",
                "status": "completed",
                "created_at": Utc::now() - chrono::Duration::days(3)
            })
        ]
    }

    pub fn get_withdraws(&self, currency: &str) -> Vec<serde_json::Value> {
        // Generate mock withdrawal history
        vec![
            json!({
                "id": "wth_001",
                "currency": currency,
                "amount": "2000.00",
                "status": "completed",
                "created_at": Utc::now() - chrono::Duration::days(5)
            })
        ]
    }

    pub fn get_user_profile(&self, user_id: &str) -> Option<serde_json::Value> {
        self.users.get(user_id).map(|user| {
            json!({
                "id": user.id,
                "email": user.email,
                "username": user.username,
                "risk_level": user.risk_level,
                "permissions": user.permissions,
                "created_at": user.created_at
            })
        })
    }

    pub fn get_api_keys(&self) -> Vec<serde_json::Value> {
        self.api_keys.values().map(|key| {
            json!({
                "id": key.id,
                "name": key.name,
                "key": key.key,
                "permissions": key.permissions,
                "created_at": key.created_at,
                "last_used": key.last_used
            })
        }).collect()
    }

    pub fn create_order(&self, user_id: &str, market: &str, side: &str, order_type: &str, size: &str, price: &str) -> serde_json::Value {
        let mut orders = self.orders.lock().unwrap();
        let order_id = format!("ord_{}", orders.len() + 1);
        let now = Utc::now();

        let order = OrderData {
            id: order_id.clone(),
            user_id: user_id.to_string(),
            market: market.to_string(),
            side: side.to_string(),
            order_type: order_type.to_string(),
            size: size.to_string(),
            price: price.to_string(),
            filled_size: "0.0".to_string(),
            remaining_size: size.to_string(),
            status: "pending".to_string(),
            created_at: now,
            updated_at: now,
        };

        orders.insert(order_id.clone(), order);

        json!({
            "order_id": order_id,
            "status": "pending",
            "market": market,
            "side": side,
            "order_type": order_type,
            "size": size,
            "price": price,
            "created_at": now
        })
    }

    pub fn cancel_order(&self, order_id: &str) -> Option<serde_json::Value> {
        let mut orders = self.orders.lock().unwrap();
        if let Some(order) = orders.get_mut(order_id) {
            order.status = "cancelled".to_string();
            order.updated_at = Utc::now();
            
            Some(json!({
                "order_id": order_id,
                "status": "cancelled",
                "updated_at": order.updated_at
            }))
        } else {
            None
        }
    }

    pub fn get_currencies(&self) -> Vec<serde_json::Value> {
        vec![
            json!({
                "id": "BTC",
                "name": "Bitcoin",
                "symbol": "BTC",
                "type": "coin",
                "deposit_enabled": true,
                "withdrawal_enabled": true,
                "deposit_fee": "0.0",
                "withdrawal_fee": "0.0005",
                "min_withdrawal_amount": "0.001",
                "withdrawal_limit_24h": "10.0",
                "withdrawal_limit_72h": "50.0",
                "base_factor": 8,
                "precision": 8,
                "position": 1,
                "icon_url": "https://example.com/btc.png"
            }),
            json!({
                "id": "ETH",
                "name": "Ethereum",
                "symbol": "ETH",
                "type": "coin",
                "deposit_enabled": true,
                "withdrawal_enabled": true,
                "deposit_fee": "0.0",
                "withdrawal_fee": "0.01",
                "min_withdrawal_amount": "0.01",
                "withdrawal_limit_24h": "100.0",
                "withdrawal_limit_72h": "500.0",
                "base_factor": 18,
                "precision": 8,
                "position": 2,
                "icon_url": "https://example.com/eth.png"
            }),
            json!({
                "id": "USD",
                "name": "US Dollar",
                "symbol": "USD",
                "type": "fiat",
                "deposit_enabled": true,
                "withdrawal_enabled": true,
                "deposit_fee": "0.0",
                "withdrawal_fee": "0.0",
                "min_withdrawal_amount": "10.0",
                "withdrawal_limit_24h": "10000.0",
                "withdrawal_limit_72h": "50000.0",
                "base_factor": 2,
                "precision": 2,
                "position": 3,
                "icon_url": "https://example.com/usd.png"
            })
        ]
    }
}
