#!/usr/bin/env python3
"""
Load real market data into Redis for the Orbitex trading API
This script populates Redis with realistic market data for testing
"""

import redis
import json
import time
import random
from decimal import Decimal
from datetime import datetime, timezone

def connect_redis():
    """Connect to Redis using environment variables or defaults"""
    try:
        # Try to get Redis URL from environment
        import os
        redis_url = os.getenv('REDIS_URL', 'redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565')
        r = redis.from_url(redis_url)
        r.ping()  # Test connection
        print(f"✅ Connected to Redis at {redis_url}")
        return r
    except Exception as e:
        print(f"❌ Failed to connect to Redis: {e}")
        return None

def load_markets(r):
    """Load market definitions into Redis"""
    markets = [
        {
            "symbol": "SUI-USDC",
            "name": "Bitcoin / US Dollar",
            "base_currency": "SUI",
            "quote_currency": "USDC",
            "min_order_size": "0.001",
            "max_order_size": "1000",
            "price_increment": "0.01",
            "size_increment": "0.001",
            "status": "active"
        },
        {
            "symbol": "TON-USDC",
            "name": "Ethereum / US Dollar",
            "base_currency": "TON",
            "quote_currency": "USDC",
            "min_order_size": "0.01",
            "max_order_size": "10000",
            "price_increment": "0.01",
            "size_increment": "0.01",
            "status": "active"
        },
        {
            "symbol": "NEAR-USDC",
            "name": "Solana / US Dollar",
            "base_currency": "NEAR",
            "quote_currency": "USDC",
            "min_order_size": "0.1",
            "max_order_size": "100000",
            "price_increment": "0.01",
            "size_increment": "0.1",
            "status": "active"
        },
        {
            "symbol": "ARB-USDC",
            "name": "Cardano / US Dollar",
            "base_currency": "ARB",
            "quote_currency": "USDC",
            "min_order_size": "1",
            "max_order_size": "1000000",
            "price_increment": "0.001",
            "size_increment": "1",
            "status": "active"
        }
    ]
    
    r.set("markets:list", json.dumps(markets))
    print(f"✅ Loaded {len(markets)} markets into Redis")
    return [m["symbol"] for m in markets]

def load_orderbook_data(r, markets):
    """Load realistic orderbook data into Redis"""
    for market in markets:
        # Generate realistic orderbook data
        base_price = {
            "SUI-USDC": 50000,
            "TON-USDC": 3000,
            "NEAR-USDC": 100,
            "ARB-USDC": 0.5
        }.get(market, 100)
        
        # Generate bids (buy orders) - prices below current price
        bids = []
        for i in range(20):
            price = base_price * (1 - (i + 1) * 0.001)  # 0.1% increments
            quantity = random.uniform(0.1, 10.0)
            bids.append({
                "price": round(price, 2),
                "quantity": round(quantity, 3),
                "order_count": random.randint(1, 50)
            })
        
        # Generate asks (sell orders) - prices above current price
        asks = []
        for i in range(20):
            price = base_price * (1 + (i + 1) * 0.001)  # 0.1% increments
            quantity = random.uniform(0.1, 10.0)
            asks.append({
                "price": round(price, 2),
                "quantity": round(quantity, 3),
                "order_count": random.randint(1, 50)
            })
        
        orderbook = {
            "market": market,
            "bids": bids,
            "asks": asks,
            "last_price": base_price,
            "last_quantity": round(random.uniform(0.1, 5.0), 3),
            "timestamp": datetime.now(timezone.utc).isoformat()
        }
        
        r.set(f"orderbook:{market}", json.dumps(orderbook))
        print(f"✅ Loaded orderbook for {market}")

def load_ticker_data(r, markets):
    """Load realistic ticker data into Redis"""
    for market in markets:
        base_price = {
            "SUI-USDC": 50000,
            "TON-USDC": 3000,
            "NEAR-USDC": 100,
            "ARB-USDC": 0.5
        }.get(market, 100)
        
        # Generate realistic ticker data
        last_price = base_price * random.uniform(0.98, 1.02)  # ±2% variation
        high = last_price * random.uniform(1.01, 1.05)  # 1-5% above
        low = last_price * random.uniform(0.95, 0.99)   # 1-5% below
        volume = random.uniform(100, 10000)
        change = last_price - base_price
        change_percent = (change / base_price) * 100
        
        # Get best bid/ask from orderbook
        orderbook_key = f"orderbook:{market}"
        orderbook_json = r.get(orderbook_key)
        bid = None
        ask = None
        
        if orderbook_json:
            try:
                orderbook = json.loads(orderbook_json)
                if orderbook.get("bids"):
                    bid = orderbook["bids"][0]["price"]
                if orderbook.get("asks"):
                    ask = orderbook["asks"][0]["price"]
            except:
                pass
        
        ticker = {
            "market": market,
            "last_price": round(last_price, 2),
            "bid": round(bid, 2) if bid else None,
            "ask": round(ask, 2) if ask else None,
            "high": round(high, 2),
            "low": round(low, 2),
            "volume": round(volume, 2),
            "change": round(change, 2),
            "change_percent": round(change_percent, 2),
            "timestamp": datetime.now(timezone.utc).isoformat()
        }
        
        r.set(f"ticker:{market}", json.dumps(ticker))
        print(f"✅ Loaded ticker for {market}")

def load_trade_data(r, markets):
    """Load recent trade data into Redis"""
    for market in markets:
        base_price = {
            "SUI-USDC": 50000,
            "TON-USDC": 3000,
            "NEAR-USDC": 100,
            "ARB-USDC": 0.5
        }.get(market, 100)
        
        # Generate recent trades
        trades = []
        current_time = datetime.now(timezone.utc)
        
        for i in range(50):  # Last 50 trades
            price = base_price * random.uniform(0.98, 1.02)
            quantity = random.uniform(0.01, 5.0)
            side = random.choice(["buy", "sell"])
            
            trade_time = current_time.timestamp() - (i * random.uniform(1, 300))  # Random time in last 4 hours
            
            trade = {
                "id": f"trade_{market}_{i}_{int(trade_time)}",
                "market": market,
                "side": side,
                "size": round(quantity, 3),
                "price": round(price, 2),
                "fee": round(price * quantity * 0.001, 4),  # 0.1% fee
                "fee_currency": "USDC",
                "created_at": datetime.fromtimestamp(trade_time, timezone.utc).isoformat()
            }
            trades.append(trade)
        
        # Sort by timestamp (newest first)
        trades.sort(key=lambda x: x["created_at"], reverse=True)
        
        r.set(f"trades:{market}", json.dumps(trades))
        print(f"✅ Loaded {len(trades)} trades for {market}")

def update_market_data_continuously(r, markets):
    """Continuously update market data to simulate real-time trading"""
    print("🔄 Starting continuous market data updates...")
    
    try:
        while True:
            for market in markets:
                # Update ticker prices
                ticker_key = f"ticker:{market}"
                ticker_json = r.get(ticker_key)
                
                if ticker_json:
                    ticker = json.loads(ticker_json)
                    base_price = ticker["last_price"]
                    
                    # Simulate price movement
                    price_change = random.uniform(-0.002, 0.002)  # ±0.2% change
                    new_price = base_price * (1 + price_change)
                    
                    # Update ticker
                    ticker["last_price"] = round(new_price, 2)
                    ticker["change"] = round(new_price - 50000, 2)  # Assuming base price
                    ticker["change_percent"] = round(((new_price - 50000) / 50000) * 100, 2)
                    ticker["timestamp"] = datetime.now(timezone.utc).isoformat()
                    
                    r.set(ticker_key, json.dumps(ticker))
                
                # Update orderbook occasionally
                if random.random() < 0.1:  # 10% chance each iteration
                    orderbook_key = f"orderbook:{market}"
                    orderbook_json = r.get(orderbook_key)
                    
                    if orderbook_json:
                        orderbook = json.loads(orderbook_json)
                        
                        # Slightly adjust some prices
                        for bid in orderbook["bids"][:5]:  # Top 5 bids
                            if random.random() < 0.3:  # 30% chance
                                bid["price"] = round(bid["price"] * random.uniform(0.999, 1.001), 2)
                        
                        for ask in orderbook["asks"][:5]:  # Top 5 asks
                            if random.random() < 0.3:  # 30% chance
                                ask["price"] = round(ask["price"] * random.uniform(0.999, 1.001), 2)
                        
                        orderbook["timestamp"] = datetime.now(timezone.utc).isoformat()
                        r.set(orderbook_key, json.dumps(orderbook))
            
            time.sleep(5)  # Update every 5 seconds
            
    except KeyboardInterrupt:
        print("\n🛑 Stopping market data updates")

def main():
    """Main function to load and update market data"""
    print("🚀 Starting Orbitex Market Data Loader")
    
    # Connect to Redis
    r = connect_redis()
    if not r:
        return
    
    # Load initial data
    markets = load_markets(r)
    load_orderbook_data(r, markets)
    load_ticker_data(r, markets)
    load_trade_data(r, markets)
    
    print("\n✅ Initial market data loaded successfully!")
    print("📊 Markets loaded:", ", ".join(markets))
    
    # Ask user if they want continuous updates
    try:
        response = input("\n🔄 Start continuous market data updates? (y/n): ").lower()
        if response in ['y', 'yes']:
            update_market_data_continuously(r, markets)
    except KeyboardInterrupt:
        print("\n👋 Goodbye!")

if __name__ == "__main__":
    main()
