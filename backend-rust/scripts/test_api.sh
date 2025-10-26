#!/bin/bash

# Orbitex Backend API Test Script
echo "🚀 Testing Orbitex Backend API Endpoints"
echo "=========================================="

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
echo "Orders:"
curl -s -X GET "$BASE_URL/api/v2/orders" | jq .

echo -e "\nUser Trades:"
curl -s -X GET "$BASE_URL/api/v2/trades" | jq .

# Test account endpoints
echo -e "\n💰 Account:"
echo "------------"
echo "Accounts:"
curl -s -X GET "$BASE_URL/api/v2/accounts" | jq .

echo -e "\nBalance (USD):"
curl -s -X GET "$BASE_URL/api/v2/accounts/USD/balance" | jq .

echo -e "\nDeposits (USD):"
curl -s -X GET "$BASE_URL/api/v2/accounts/USD/deposits" | jq .

echo -e "\nWithdraws (USD):"
curl -s -X GET "$BASE_URL/api/v2/accounts/USD/withdraws" | jq .

# Test user endpoints
echo -e "\n👤 User:"
echo "--------"
echo "Profile:"
curl -s -X GET "$BASE_URL/api/v2/user/profile" | jq .

echo -e "\nAPI Keys:"
curl -s -X GET "$BASE_URL/api/v2/user/api-keys" | jq .

echo -e "\n✅ API Testing Complete!"
