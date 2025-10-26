#!/usr/bin/env python3
"""
Simple market data loader for Redis - no user interaction required
"""

import redis
import json
import random
from datetime import datetime, timezone
import os

def connect_redis():
    """Connect to Redis"""
    try:
        redis_url = os.getenv('REDIS_URL', 'redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565')
        r = redis.from_url(redis_url)
        r.ping()
        print(f"✅ Connected to Redis at {redis_url}")
        return r
    except Exception as e:
        print(f"❌ Failed to connect to Redis: {e}")
        return None

def load_markets(r):
    """Load market definitions"""
    markets = [
        {
            "symbol": "BTC-USD",
            "name": "Bitcoin / US Dollar",
            "base_currency": "BTC",
            "quote_currency": "USD",
            "min_order_size": "0.001",
            "max_order_size": "1000",
            "price_increment": "0.01",
            "size_increment": "0.001",
            "status": "active"
        },
        {
            "symbol": "ETH-USD",
            "name": "Ethereum / US Dollar",
            "base_currency": "ETH",
            "quote_currency": "USD",
            "min_order_size": "0.01",
            "max_order_size": "10000",
            "price_increment": "0.01",
            "size_increment": "0.01",
            "status": "active"
        },
        {
            "symbol": "SOL-USD",
            "name": "Solana / US Dollar",
            "base_currency": "SOL",
            "quote_currency": "USD",
            "min_order_size": "0.1",
            "max_order_size": "100000",
            "price_increment": "0.01",
            "size_increment": "0.1",
            "status": "active"
        }
    ]
    
    r.set("markets:list", json.dumps(markets))
    print(f"✅ Loaded {len(markets)} markets")
    return [m["symbol"] for m in markets]

def load_orderbook_data(r, markets):
    """Load orderbook data"""
    for market in markets:
        base_price = {"BTC-USD": 50000, "ETH-USD": 3000, "SOL-USD": 100}.get(market, 100)
        
        bids = []
        for i in range(10):
            price = base_price * (1 - (i + 1) * 0.001)
            quantity = random.uniform(0.1, 5.0)
            bids.append({
                "price": round(price, 2),
                "quantity": round(quantity, 3),
                "order_count": random.randint(1, 20)
            })
        
        asks = []
        for i in range(10):
            price = base_price * (1 + (i + 1) * 0.001)
            quantity = random.uniform(0.1, 5.0)
            asks.append({
                "price": round(price, 2),
                "quantity": round(quantity, 3),
                "order_count": random.randint(1, 20)
            })
        
        orderbook = {
            "market": market,
            "bids": bids,
            "asks": asks,
            "last_price": base_price,
            "timestamp": datetime.now(timezone.utc).isoformat()
        }
        
        r.set(f"orderbook:{market}", json.dumps(orderbook))
        print(f"✅ Loaded orderbook for {market}")

def load_ticker_data(r, markets):
    """Load ticker data"""
    for market in markets:
        base_price = {"BTC-USD": 50000, "ETH-USD": 3000, "SOL-USD": 100}.get(market, 100)
        
        last_price = base_price * random.uniform(0.98, 1.02)
        high = last_price * 1.02
        low = last_price * 0.98
        volume = random.uniform(100, 5000)
        
        ticker = {
            "market": market,
            "last_price": round(last_price, 2),
            "high": round(high, 2),
            "low": round(low, 2),
            "volume": round(volume, 2),
            "change": round(last_price - base_price, 2),
            "change_percent": round(((last_price - base_price) / base_price) * 100, 2),
            "timestamp": datetime.now(timezone.utc).isoformat()
        }
        
        r.set(f"ticker:{market}", json.dumps(ticker))
        print(f"✅ Loaded ticker for {market}")

def load_trade_data(r, markets):
    """Load trade data"""
    for market in markets:
        base_price = {"BTC-USD": 50000, "ETH-USD": 3000, "SOL-USD": 100}.get(market, 100)
        
        trades = []
        current_time = datetime.now(timezone.utc)
        
        for i in range(20):
            price = base_price * random.uniform(0.98, 1.02)
            quantity = random.uniform(0.01, 2.0)
            side = random.choice(["buy", "sell"])
            
            trade_time = current_time.timestamp() - (i * random.uniform(1, 60))
            
            trade = {
                "id": f"trade_{market}_{i}",
                "market": market,
                "side": side,
                "size": round(quantity, 3),
                "price": round(price, 2),
                "fee": round(price * quantity * 0.001, 4),
                "fee_currency": "USD",
                "created_at": datetime.fromtimestamp(trade_time, timezone.utc).isoformat()
            }
            trades.append(trade)
        
        trades.sort(key=lambda x: x["created_at"], reverse=True)
        r.set(f"trades:{market}", json.dumps(trades))
        print(f"✅ Loaded {len(trades)} trades for {market}")

def main():
    print("🚀 Loading market data into Redis...")
    
    r = connect_redis()
    if not r:
        return
    
    markets = load_markets(r)
    load_orderbook_data(r, markets)
    load_ticker_data(r, markets)
    load_trade_data(r, markets)
    
    print("\n✅ Market data loaded successfully!")
    print("📊 Markets:", ", ".join(markets))

if __name__ == "__main__":
    main()
