#!/usr/bin/env python3
"""
Load comprehensive mock data for Orbitex trading functionality testing
"""

import redis
import json
import time
import random
import sys
import os

# Configuration
REDIS_URL = os.getenv('REDIS_URL', 'redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565')

def connect_redis():
    """Connect to Redis"""
    try:
        r = redis.from_url(REDIS_URL)
        r.ping()
        print("✅ Connected to Redis successfully")
        return r
    except Exception as e:
        print(f"❌ Failed to connect to Redis: {e}")
        sys.exit(1)

def load_markets(r):
    """Load market data"""
    print("\n📊 Loading markets...")
    
    markets = [
        {"symbol": "BTC-USD", "name": "Bitcoin", "base": "BTC", "quote": "USD"},
        {"symbol": "ETH-USD", "name": "Ethereum", "base": "ETH", "quote": "USD"},
        {"symbol": "SOL-USD", "name": "Solana", "base": "SOL", "quote": "USD"},
        {"symbol": "ADA-USD", "name": "Cardano", "base": "ADA", "quote": "USD"},
        {"symbol": "DOT-USD", "name": "Polkadot", "base": "DOT", "quote": "USD"}
    ]
    
    market_symbols = [m["symbol"] for m in markets]
    r.sadd("markets", *market_symbols)
    
    for market in markets:
        r.set(f"market:{market['symbol']}", json.dumps(market))
    
    print(f"✅ Loaded {len(markets)} markets")
    return market_symbols

def load_ticker_data(r, markets):
    """Load ticker data for markets"""
    print("\n📈 Loading ticker data...")
    
    for market in markets:
        base_price = random.uniform(100, 50000)
        if "BTC" in market:
            base_price = random.uniform(40000, 50000)
        elif "ETH" in market:
            base_price = random.uniform(2000, 4000)
        
        ticker = {
            "market": market,
            "last_price": f"{base_price:.2f}",
            "bid": f"{base_price - 0.5:.2f}",
            "ask": f"{base_price + 0.5:.2f}",
            "high": f"{base_price + 10:.2f}",
            "low": f"{base_price - 10:.2f}",
            "volume": f"{random.uniform(100, 1000):.2f}",
            "change": f"{random.uniform(-100, 100):.2f}",
            "change_percent": f"{random.uniform(-5, 5):.2f}",
            "timestamp": int(time.time())
        }
        
        r.set(f"ticker:{market}", json.dumps(ticker))
    
    print(f"✅ Loaded ticker data for {len(markets)} markets")

def load_orderbook_data(r, markets):
    """Load orderbook data for markets"""
    print("\n📋 Loading orderbook data...")
    
    for market in markets:
        ticker_data = r.get(f"ticker:{market}")
        if ticker_data:
            ticker = json.loads(ticker_data)
            base_price = float(ticker["last_price"])
        else:
            base_price = random.uniform(100, 50000)
        
        bids = []
        asks = []
        
        for i in range(10):
            bid_price = base_price - (i * 0.5)
            bid_size = random.uniform(0.1, 5)
            bids.append([f"{bid_price:.2f}", f"{bid_size:.3f}"])
            
            ask_price = base_price + (i * 0.5)
            ask_size = random.uniform(0.1, 5)
            asks.append([f"{ask_price:.2f}", f"{ask_size:.3f}"])
        
        orderbook = {
            "market": market,
            "bids": bids,
            "asks": asks,
            "timestamp": int(time.time())
        }
        
        r.set(f"orderbook:{market}", json.dumps(orderbook))
    
    print(f"✅ Loaded orderbook data for {len(markets)} markets")

def load_users_and_accounts(r):
    """Load mock users and accounts"""
    print("\n👥 Loading users and accounts...")
    
    users = ["user_001", "user_002", "user_003", "user_004", "user_005"]
    currencies = ["USD", "BTC", "ETH"]
    
    for user_id in users:
        r.sadd("users", user_id)
        
        for currency in currencies:
            if currency == "USD":
                balance = random.uniform(10000, 100000)
            else:
                balance = random.uniform(0.1, 10)
            
            account = {
                "user_id": user_id,
                "currency": currency,
                "balance": f"{balance:.8f}",
                "locked": "0.00000000",
                "available": f"{balance:.8f}",
                "updated_at": int(time.time())
            }
            
            r.set(f"account:{user_id}:{currency}", json.dumps(account))
    
    print(f"✅ Loaded {len(users)} users with accounts")
    return users

def load_orders(r, users, markets):
    """Load mock orders"""
    print("\n📝 Loading orders...")
    
    order_types = ["limit", "market"]
    sides = ["buy", "sell"]
    statuses = ["open", "filled", "cancelled"]
    
    orders = []
    
    for i in range(20):
        user_id = random.choice(users)
        market = random.choice(markets)
        order_type = random.choice(order_types)
        side = random.choice(sides)
        status = random.choice(statuses)
        
        ticker_data = r.get(f"ticker:{market}")
        if ticker_data:
            ticker = json.loads(ticker_data)
            base_price = float(ticker["last_price"])
        else:
            base_price = random.uniform(100, 50000)
        
        if order_type == "limit":
            if side == "buy":
                price = base_price - random.uniform(0.1, 5)
            else:
                price = base_price + random.uniform(0.1, 5)
        else:
            price = base_price
        
        quantity = random.uniform(0.001, 5)
        
        order = {
            "id": f"order_{i:06d}",
            "user_id": user_id,
            "market": market,
            "side": side,
            "order_type": order_type,
            "price": f"{price:.2f}",
            "quantity": f"{quantity:.6f}",
            "filled_quantity": f"{quantity * random.uniform(0, 1):.6f}",
            "remaining_quantity": f"{quantity * random.uniform(0, 1):.6f}",
            "status": status,
            "created_at": int(time.time() - random.uniform(0, 86400)),
            "updated_at": int(time.time())
        }
        
        orders.append(order)
        r.set(f"order:{order['id']}", json.dumps(order))
        r.sadd(f"orders:{user_id}", order['id'])
        r.sadd(f"orders:{market}", order['id'])
    
    print(f"✅ Loaded {len(orders)} orders")
    return orders

def main():
    """Main function to load all mock data"""
    print("🚀 Loading Orbitex Trading Mock Data")
    print("=" * 50)
    
    r = connect_redis()
    
    if len(sys.argv) > 1 and sys.argv[1] == "--clear":
        print("\n🗑️  Clearing existing data...")
        r.flushdb()
        print("✅ Cleared existing data")
    
    markets = load_markets(r)
    load_ticker_data(r, markets)
    load_orderbook_data(r, markets)
    users = load_users_and_accounts(r)
    orders = load_orders(r, users, markets)
    
    print("\n" + "=" * 50)
    print("✅ All mock data loaded successfully!")
    print(f"📊 Markets: {len(markets)}")
    print(f"👥 Users: {len(users)}")
    print(f"📝 Orders: {len(orders)}")
    print("\n🎯 Ready for trading functionality testing!")

if __name__ == "__main__":
    main()
