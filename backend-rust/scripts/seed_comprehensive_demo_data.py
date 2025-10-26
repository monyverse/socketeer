#!/usr/bin/env python3
"""
Comprehensive demo data seeder for Orbitex trading platform
This script seeds all necessary data for the frontend to work properly
"""

import json
import time
import random
import sys
import os
import requests
from datetime import datetime, timedelta
import uuid

# Configuration
API_BASE_URL = "http://localhost:8080"
ORBISIGNER_URL = "http://localhost:3001"
DEMO_USER_EMAIL = "admin@orbisigner.io"
DEMO_USER_PASSWORD = "admin123"

def create_demo_user():
    """Create demo user in Orbisigner"""
    print("🔐 Creating demo user in Orbisigner...")
    
    # Register user
    register_data = {
        "email": DEMO_USER_EMAIL,
        "password": DEMO_USER_PASSWORD,
        "username": "admin",
        "data": json.dumps({
            "first_name": "Admin",
            "last_name": "User",
            "kyc_level": 3,
            "email_verified": True
        })
    }
    
    try:
        response = requests.post(f"{ORBISIGNER_URL}/api/v2/orbisigner/identity/users", data=register_data)
        if response.status_code == 201:
            print("✅ Demo user created successfully")
            return response.json()
        else:
            print(f"⚠️ User might already exist: {response.status_code}")
    except Exception as e:
        print(f"⚠️ Could not create user (might already exist): {e}")
    
    # Try to login to get token
    login_data = {
        "email": DEMO_USER_EMAIL,
        "password": DEMO_USER_PASSWORD
    }
    
    try:
        response = requests.post(f"{ORBISIGNER_URL}/api/v2/orbisigner/identity/sessions", data=login_data)
        if response.status_code == 201:
            print("✅ Demo user login successful")
            return response.json()
        else:
            print(f"❌ Login failed: {response.status_code}")
            return None
    except Exception as e:
        print(f"❌ Login failed: {e}")
        return None

def create_comprehensive_markets():
    """Create comprehensive market data"""
    print("📈 Creating comprehensive market data...")
    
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
            "position": 1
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
            "position": 2
        },
        {
            "id": "bnbusdt",
            "name": "BNB-USDT",
            "base_unit": "bnb",
            "quote_unit": "usdt",
            "base_currency": "BNB",
            "quote_currency": "USDT",
            "amount_precision": 8,
            "price_precision": 2,
            "min_amount": "0.01",
            "min_price": "0.01",
            "max_price": "10000.00",
            "state": "enabled",
            "position": 3
        },
        {
            "id": "adausdt",
            "name": "ADA-USDT",
            "base_unit": "ada",
            "quote_unit": "usdt",
            "base_currency": "ADA",
            "quote_currency": "USDT",
            "amount_precision": 8,
            "price_precision": 4,
            "min_amount": "1.0",
            "min_price": "0.0001",
            "max_price": "100.00",
            "state": "enabled",
            "position": 4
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
            "min_amount": "0.01",
            "min_price": "0.01",
            "max_price": "10000.00",
            "state": "enabled",
            "position": 5
        }
    ]
    
    return markets

def create_comprehensive_tickers():
    """Create comprehensive ticker data"""
    print("📊 Creating comprehensive ticker data...")
    
    tickers = []
    markets = create_comprehensive_markets()
    
    for market in markets:
        # Generate realistic price data
        base_price = {
            "btc": 43250.50,
            "eth": 2650.75,
            "bnb": 315.20,
            "ada": 0.4850,
            "sol": 98.45
        }.get(market["base_unit"], 1.0)
        
        # Add some random variation
        price_variation = random.uniform(0.95, 1.05)
        current_price = base_price * price_variation
        
        # Generate 24h data
        high_24h = current_price * random.uniform(1.02, 1.08)
        low_24h = current_price * random.uniform(0.92, 0.98)
        open_24h = current_price * random.uniform(0.98, 1.02)
        volume_24h = random.uniform(1000000, 50000000)
        
        # Calculate change
        change_24h = ((current_price - open_24h) / open_24h) * 100
        
        ticker = {
            "market": market["id"],
            "at": int(time.time()),
            "ticker": {
                "at": int(time.time()),
                "last": f"{current_price:.2f}",
                "open": f"{open_24h:.2f}",
                "high": f"{high_24h:.2f}",
                "low": f"{low_24h:.2f}",
                "volume": f"{volume_24h:.2f}",
                "amount": f"{volume_24h:.2f}",
                "avg_price": f"{current_price:.2f}",
                "price_change_percent": f"{change_24h:.2f}%"
            }
        }
        tickers.append(ticker)
    
    return tickers

def create_comprehensive_accounts():
    """Create comprehensive account balances"""
    print("💰 Creating comprehensive account balances...")
    
    accounts = [
        {
            "currency": "USDT",
            "balance": "10000.00",
            "locked": "500.00",
            "available": "9500.00"
        },
        {
            "currency": "BTC",
            "balance": "2.5",
            "locked": "0.1",
            "available": "2.4"
        },
        {
            "currency": "ETH",
            "balance": "15.0",
            "locked": "1.0",
            "available": "14.0"
        },
        {
            "currency": "BNB",
            "balance": "50.0",
            "locked": "5.0",
            "available": "45.0"
        },
        {
            "currency": "ADA",
            "balance": "10000.0",
            "locked": "1000.0",
            "available": "9000.0"
        },
        {
            "currency": "SOL",
            "balance": "100.0",
            "locked": "10.0",
            "available": "90.0"
        }
    ]
    
    return accounts

def create_comprehensive_orders():
    """Create comprehensive order data"""
    print("📋 Creating comprehensive order data...")
    
    orders = []
    markets = create_comprehensive_markets()
    
    for i in range(20):
        market = random.choice(markets)
        side = random.choice(["buy", "sell"])
        order_type = random.choice(["limit", "market"])
        
        # Generate realistic prices
        base_price = {
            "btc": 43250.50,
            "eth": 2650.75,
            "bnb": 315.20,
            "ada": 0.4850,
            "sol": 98.45
        }.get(market["base_unit"], 1.0)
        
        price = base_price * random.uniform(0.95, 1.05)
        size = random.uniform(0.001, 1.0)
        
        order = {
            "id": str(uuid.uuid4()),
            "uuid": str(uuid.uuid4()),
            "side": side,
            "ord_type": order_type,
            "price": f"{price:.2f}",
            "avg_price": f"{price:.2f}",
            "state": random.choice(["wait", "done", "cancel"]),
            "market": market["id"],
            "created_at": (datetime.now() - timedelta(days=random.randint(0, 30))).isoformat(),
            "updated_at": datetime.now().isoformat(),
            "origin_volume": f"{size:.8f}",
            "remaining_volume": f"{size * random.uniform(0, 1):.8f}",
            "executed_volume": f"{size * random.uniform(0, 1):.8f}",
            "maker_fee": "0.001",
            "taker_fee": "0.001",
            "trades_count": random.randint(0, 5)
        }
        orders.append(order)
    
    return orders

def create_comprehensive_trades():
    """Create comprehensive trade data"""
    print("🔄 Creating comprehensive trade data...")
    
    trades = []
    markets = create_comprehensive_markets()
    
    for i in range(50):
        market = random.choice(markets)
        side = random.choice(["buy", "sell"])
        
        # Generate realistic prices
        base_price = {
            "btc": 43250.50,
            "eth": 2650.75,
            "bnb": 315.20,
            "ada": 0.4850,
            "sol": 98.45
        }.get(market["base_unit"], 1.0)
        
        price = base_price * random.uniform(0.98, 1.02)
        amount = random.uniform(0.001, 0.1)
        total = price * amount
        fee = total * 0.001
        
        trade = {
            "id": str(uuid.uuid4()),
            "price": f"{price:.2f}",
            "amount": f"{amount:.8f}",
            "total": f"{total:.2f}",
            "fee_currency": "USDT",
            "fee": f"{fee:.4f}",
            "fee_amount": f"{fee:.4f}",
            "market": market["id"],
            "created_at": (datetime.now() - timedelta(hours=random.randint(0, 24))).isoformat(),
            "taker_type": side,
            "side": side,
            "order_id": str(uuid.uuid4())
        }
        trades.append(trade)
    
    return trades

def create_order_book_data():
    """Create order book data"""
    print("📚 Creating order book data...")
    
    markets = create_comprehensive_markets()
    order_books = {}
    
    for market in markets:
        base_price = {
            "btc": 43250.50,
            "eth": 2650.75,
            "bnb": 315.20,
            "ada": 0.4850,
            "sol": 98.45
        }.get(market["base_unit"], 1.0)
        
        # Generate asks (sell orders)
        asks = []
        for i in range(20):
            price = base_price * (1.001 + i * 0.001)
            amount = random.uniform(0.01, 1.0)
            asks.append([f"{price:.2f}", f"{amount:.8f}"])
        
        # Generate bids (buy orders)
        bids = []
        for i in range(20):
            price = base_price * (0.999 - i * 0.001)
            amount = random.uniform(0.01, 1.0)
            bids.append([f"{price:.2f}", f"{amount:.8f}"])
        
        order_books[market["id"]] = {
            "asks": asks,
            "bids": bids
        }
    
    return order_books

def seed_data_to_backend():
    """Seed all data to the backend"""
    print("🌱 Seeding data to backend...")
    
    # Create comprehensive data
    markets = create_comprehensive_markets()
    tickers = create_comprehensive_tickers()
    accounts = create_comprehensive_accounts()
    orders = create_comprehensive_orders()
    trades = create_comprehensive_trades()
    order_books = create_order_book_data()
    
    # Save to files for the backend to load
    data = {
        "markets": markets,
        "tickers": tickers,
        "accounts": accounts,
        "orders": orders,
        "trades": trades,
        "order_books": order_books,
        "timestamp": datetime.now().isoformat()
    }
    
    # Save to JSON file
    with open("/Users/cryptodelic/Documents/2025Projects/Orbitex/Development/OrbitexExchange/backend-rust/demo_data.json", "w") as f:
        json.dump(data, f, indent=2)
    
    print("✅ Demo data saved to demo_data.json")
    print(f"📊 Created {len(markets)} markets")
    print(f"📈 Created {len(tickers)} tickers")
    print(f"💰 Created {len(accounts)} account balances")
    print(f"📋 Created {len(orders)} orders")
    print(f"🔄 Created {len(trades)} trades")
    print(f"📚 Created order books for {len(order_books)} markets")

def main():
    """Main function"""
    print("🚀 Starting comprehensive demo data seeding...")
    print("=" * 60)
    
    # Create demo user
    user_data = create_demo_user()
    if user_data:
        print(f"👤 Demo user: {DEMO_USER_EMAIL}")
        if 'csrf_token' in user_data:
            print(f"🔑 CSRF Token: {user_data['csrf_token']}")
    
    # Seed comprehensive data
    seed_data_to_backend()
    
    print("=" * 60)
    print("✅ Comprehensive demo data seeding completed!")
    print("🎯 Frontend should now work with:")
    print("   - Market data and tickers")
    print("   - Account balances")
    print("   - Order history")
    print("   - Trade history")
    print("   - Order book data")
    print("🔗 Login with: admin@orbisigner.io / admin123")

if __name__ == "__main__":
    main()
