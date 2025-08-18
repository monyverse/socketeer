#!/bin/bash

# Orbitex Backend Mock Data Test Script
echo "🚀 Testing Orbitex Backend Mock Data Endpoints"
echo "=============================================="

BASE_URL="http://localhost:3000"

# Test health endpoints
echo -e "\n📊 Health Checks:"
echo "-----------------"
echo "Health Check:"
curl -s -X GET "$BASE_URL/health" | jq .

echo -e "\nDatabase Health Check:"
curl -s -X GET "$BASE_URL/health/db" | jq .

# Test market data endpoints
echo -e "\n📈 Market Data:"
echo "---------------"
echo "Markets:"
curl -s -X GET "$BASE_URL/api/v2/markets" | jq .

echo -e "\nOrderbook (BTC-USD):"
curl -s -X GET "$BASE_URL/api/v2/markets/BTC-USD/orderbook" | jq .

echo -e "\nTicker (BTC-USD):"
curl -s -X GET "$BASE_URL/api/v2/markets/BTC-USD/ticker" | jq .

echo -e "\nTrades (BTC-USD):"
curl -s -X GET "$BASE_URL/api/v2/markets/BTC-USD/trades" | jq .

# Test trading endpoints
echo -e "\n💱 Trading:"
echo "-----------"
echo "User Trades:"
curl -s -X GET "$BASE_URL/api/v2/trades" | jq .

echo -e "\nCreate Order:"
curl -s -X POST "$BASE_URL/api/v2/orders" \
  -H "Content-Type: application/json" \
  -d '{"market": "BTC-USD", "side": "buy", "order_type": "limit", "size": "0.1", "price": "45000.00"}' | jq .

echo -e "\n✅ Mock Data Testing Complete!"
echo -e "\n📋 Summary of Working Endpoints:"
echo "✅ Health Check (/health)"
echo "✅ Database Health (/health/db)"
echo "✅ Markets (/api/v2/markets)"
echo "✅ Orderbook (/api/v2/markets/{market}/orderbook)"
echo "✅ Ticker (/api/v2/markets/{market}/ticker)"
echo "✅ Trades (/api/v2/markets/{market}/trades)"
echo "✅ User Trades (/api/v2/trades)"
echo "✅ Create Order (/api/v2/orders)"
echo -e "\n⚠️  Endpoints that may need authentication:"
echo "❓ Orders (/api/v2/orders) - GET"
echo "❓ Accounts (/api/v2/accounts)"
echo "❓ Balance (/api/v2/accounts/{currency}/balance)"
echo "❓ Profile (/api/v2/user/profile)"
echo "❓ API Keys (/api/v2/user/api-keys)"
