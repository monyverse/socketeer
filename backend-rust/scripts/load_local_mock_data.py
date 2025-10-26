#!/usr/bin/env python3
"""
Load comprehensive mock data for Orbitex trading functionality testing
This version works with local development without external dependencies
"""

import json
import time
import random
import sys
import os

def create_mock_data():
    """Create comprehensive mock data for the trading system"""
    print("🚀 Creating Orbitex Trading Mock Data")
    print("=" * 50)
    
    # Create markets data
    markets = [
        {
            "id": "btcusdt",
            "name": "BTC-USDT",
            "base_unit": "btc",
            "quote_unit": "usdt",
            "base_currency": "BTC",
            "quote_currency": "USDT",
            "amount_precision": 8,
            "price_precision": 2,
            "min_amount": "0.001",
            "min_price": "0.01",
            "max_price": "1000000.00",
            "state": "enabled",
            "position": 1,
            "data": {},
            "engine_id": "1",
            "created_at": "2024-01-01T00:00:00Z",
            "updated_at": "2024-01-01T00:00:00Z"
        },
        {
            "id": "ethusdt",
            "name": "ETH-USDT",
            "base_unit": "eth",
            "quote_unit": "usdt",
            "base_currency": "ETH",
            "quote_currency": "USDT",
            "amount_precision": 8,
            "price_precision": 2,
            "min_amount": "0.01",
            "min_price": "0.01",
            "max_price": "100000.00",
            "state": "enabled",
            "position": 2,
            "data": {},
            "engine_id": "1",
            "created_at": "2024-01-01T00:00:00Z",
            "updated_at": "2024-01-01T00:00:00Z"
        },
        {
            "id": "solusdt",
            "name": "SOL-USDT",
            "base_unit": "sol",
            "quote_unit": "usdt",
            "base_currency": "SOL",
            "quote_currency": "USDT",
            "amount_precision": 8,
            "price_precision": 2,
            "min_amount": "0.1",
            "min_price": "0.01",
            "max_price": "10000.00",
            "state": "enabled",
            "position": 3,
            "data": {},
            "engine_id": "1",
            "created_at": "2024-01-01T00:00:00Z",
            "updated_at": "2024-01-01T00:00:00Z"
        }
    ]
    
    # Create tickers data
    tickers = []
    for market in markets:
        base_price = random.uniform(100, 50000)
        if "BTC" in market["base_currency"]:
            base_price = random.uniform(40000, 50000)
        elif "ETH" in market["base_currency"]:
            base_price = random.uniform(2000, 4000)
        elif "SOL" in market["base_currency"]:
            base_price = random.uniform(50, 200)
        
        ticker = {
            "market": market["id"],
            "at": int(time.time()),
            "ticker": {
                "buy": f"{base_price - 0.5:.2f}",
                "sell": f"{base_price + 0.5:.2f}",
                "low": f"{base_price - 10:.2f}",
                "high": f"{base_price + 10:.2f}",
                "last": f"{base_price:.2f}",
                "vol": f"{random.uniform(100, 1000):.2f}",
                "amount": f"{random.uniform(1000, 10000):.2f}",
                "price_change_percent": f"{random.uniform(-5, 5):.2f}"
            }
        }
        tickers.append(ticker)
    
    # Create account balances
    balances = [
        {
            "currency": "BTC",
            "balance": "1.50000000",
            "locked": "0.00000000",
            "updated_at": "2024-01-01T00:00:00Z"
        },
        {
            "currency": "ETH",
            "balance": "10.00000000",
            "locked": "2.00000000",
            "updated_at": "2024-01-01T00:00:00Z"
        },
        {
            "currency": "SOL",
            "balance": "100.00000000",
            "locked": "0.00000000",
            "updated_at": "2024-01-01T00:00:00Z"
        },
        {
            "currency": "USDT",
            "balance": "50000.00000000",
            "locked": "1000.00000000",
            "updated_at": "2024-01-01T00:00:00Z"
        }
    ]
    
    # Create orders
    orders = []
    for i in range(10):
        market = random.choice(markets)
        side = random.choice(["buy", "sell"])
        order_type = random.choice(["limit", "market"])
        state = random.choice(["wait", "done", "cancel"])
        
        base_price = float(next(t["ticker"]["last"] for t in tickers if t["market"] == market["id"]))
        
        if order_type == "limit":
            if side == "buy":
                price = base_price - random.uniform(0.1, 5)
            else:
                price = base_price + random.uniform(0.1, 5)
        else:
            price = base_price
        
        quantity = random.uniform(0.001, 5)
        
        order = {
            "id": i + 1,
            "market": market["id"],
            "side": side,
            "ord_type": order_type,
            "price": f"{price:.2f}",
            "volume": f"{quantity:.6f}",
            "remaining_volume": f"{quantity * random.uniform(0, 1):.6f}",
            "executed_volume": f"{quantity * random.uniform(0, 1):.6f}",
            "trades_count": random.randint(0, 5),
            "state": state,
            "created_at": "2024-01-01T00:00:00Z",
            "updated_at": "2024-01-01T00:00:00Z"
        }
        orders.append(order)
    
    # Create trades
    trades = []
    for i in range(20):
        market = random.choice(markets)
        side = random.choice(["buy", "sell"])
        
        base_price = float(next(t["ticker"]["last"] for t in tickers if t["market"] == market["id"]))
        price = base_price + random.uniform(-1, 1)
        quantity = random.uniform(0.001, 2)
        
        trade = {
            "id": i + 1,
            "market": market["id"],
            "side": side,
            "price": f"{price:.2f}",
            "volume": f"{quantity:.6f}",
            "amount": f"{price * quantity:.2f}",
            "fee": f"{price * quantity * 0.001:.6f}",
            "created_at": "2024-01-01T00:00:00Z",
            "createdAt": "2024-01-01T00:00:00Z",
            "maker_order_id": random.randint(1, 10),
            "taker_order_id": random.randint(1, 10)
        }
        trades.append(trade)
    
    # Create order book data
    orderbooks = []
    for market in markets:
        base_price = float(next(t["ticker"]["last"] for t in tickers if t["market"] == market["id"]))
        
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
            "market": market["id"],
            "at": int(time.time()),
            "asks": asks,
            "bids": bids
        }
        orderbooks.append(orderbook)
    
    # Save to files
    data_dir = "mock_data"
    os.makedirs(data_dir, exist_ok=True)
    
    with open(f"{data_dir}/markets.json", "w") as f:
        json.dump({"data": markets}, f, indent=2)
    
    with open(f"{data_dir}/tickers.json", "w") as f:
        json.dump({"data": tickers}, f, indent=2)
    
    with open(f"{data_dir}/balances.json", "w") as f:
        json.dump({"data": balances}, f, indent=2)
    
    with open(f"{data_dir}/orders.json", "w") as f:
        json.dump({"data": orders}, f, indent=2)
    
    with open(f"{data_dir}/trades.json", "w") as f:
        json.dump({"data": trades}, f, indent=2)
    
    with open(f"{data_dir}/orderbooks.json", "w") as f:
        json.dump({"data": orderbooks}, f, indent=2)
    
    print(f"✅ Created mock data files in {data_dir}/")
    print(f"📊 Markets: {len(markets)}")
    print(f"📈 Tickers: {len(tickers)}")
    print(f"💰 Balances: {len(balances)}")
    print(f"📝 Orders: {len(orders)}")
    print(f"🔄 Trades: {len(trades)}")
    print(f"📋 Order Books: {len(orderbooks)}")
    print("\n🎯 Mock data ready for testing!")

if __name__ == "__main__":
    create_mock_data()
