#!/usr/bin/env python3

import redis
import json
import time
from datetime import datetime

# Railway Redis connection details
REDIS_URL = "redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565"

def load_market_data_to_redis():
    print("🔴 Loading market data into Redis...")
    
    try:
        # Connect to Redis
        r = redis.from_url(REDIS_URL)
        
        # Test connection
        r.ping()
        print("✅ Connected to Redis successfully")
        
        # Market data
        markets = [
            "BTC-USD", "ETH-USD", "SOL-USD", "ADA-USD", "DOT-USD",
            "LINK-USD", "UNI-USD", "MATIC-USD", "AVAX-USD", "ATOM-USD"
        ]
        
        market_prices = {
            "BTC-USD": "45000.00",
            "ETH-USD": "3200.00",
            "SOL-USD": "150.00",
            "ADA-USD": "0.50",
            "DOT-USD": "7.50",
            "LINK-USD": "15.00",
            "UNI-USD": "8.00",
            "MATIC-USD": "0.80",
            "AVAX-USD": "25.00",
            "ATOM-USD": "12.00"
        }
        
        market_highs = {
            "BTC-USD": "45500.00",
            "ETH-USD": "3250.00",
            "SOL-USD": "155.00",
            "ADA-USD": "0.52",
            "DOT-USD": "7.60",
            "LINK-USD": "15.20",
            "UNI-USD": "8.10",
            "MATIC-USD": "0.82",
            "AVAX-USD": "25.50",
            "ATOM-USD": "12.20"
        }
        
        market_lows = {
            "BTC-USD": "44500.00",
            "ETH-USD": "3150.00",
            "SOL-USD": "145.00",
            "ADA-USD": "0.48",
            "DOT-USD": "7.40",
            "LINK-USD": "14.80",
            "UNI-USD": "7.90",
            "MATIC-USD": "0.78",
            "AVAX-USD": "24.50",
            "ATOM-USD": "11.80"
        }
        
        market_bids = {
            "BTC-USD": "44990.00",
            "ETH-USD": "3195.00",
            "SOL-USD": "149.50",
            "ADA-USD": "0.499",
            "DOT-USD": "7.49",
            "LINK-USD": "14.99",
            "UNI-USD": "7.99",
            "MATIC-USD": "0.799",
            "AVAX-USD": "24.99",
            "ATOM-USD": "11.99"
        }
        
        market_asks = {
            "BTC-USD": "45010.00",
            "ETH-USD": "3205.00",
            "SOL-USD": "150.50",
            "ADA-USD": "0.501",
            "DOT-USD": "7.51",
            "LINK-USD": "15.01",
            "UNI-USD": "8.01",
            "MATIC-USD": "0.801",
            "AVAX-USD": "25.01",
            "ATOM-USD": "12.01"
        }
        
        # Clear existing markets list
        r.delete("markets:list")
        
        # Add markets to list
        for market in markets:
            r.sadd("markets:list", market)
            print(f"📊 Loading {market} data into Redis...")
            
            # Create market data JSON
            market_data = {
                "market": market,
                "last_price": market_prices[market],
                "last_quantity": "1.0",
                "high": market_highs[market],
                "low": market_lows[market],
                "volume": "1000.0",
                "change": "500.0",
                "change_percent": "1.1",
                "bid": market_bids[market],
                "ask": market_asks[market],
                "timestamp": datetime.utcnow().isoformat() + "Z"
            }
            
            # Store market data in Redis
            r.set(f"market:{market}:data", json.dumps(market_data))
            r.set(f"market:{market}:last_price", market_prices[market])
            r.set(f"market:{market}:bid", market_bids[market])
            r.set(f"market:{market}:ask", market_asks[market])
            
            # Set expiration (24 hours)
            r.expire(f"market:{market}:data", 86400)
            r.expire(f"market:{market}:last_price", 86400)
            r.expire(f"market:{market}:bid", 86400)
            r.expire(f"market:{market}:ask", 86400)
            
            print(f"✅ Loaded {market} data into Redis")
        
        # Set markets list expiration
        r.expire("markets:list", 86400)
        
        # Verify data
        redis_market_count = r.scard("markets:list")
        print(f"📈 Found {redis_market_count} markets in Redis")
        
        print("📋 Available markets in Redis:")
        redis_markets = r.smembers("markets:list")
        for market in sorted(redis_markets):
            print(f"   - {market.decode()}")
        
        print("🎉 Redis data loading complete!")
        return True
        
    except Exception as e:
        print(f"❌ Failed to load data into Redis: {e}")
        return False

if __name__ == "__main__":
    load_market_data_to_redis()
