#!/bin/bash

# Test script for Orbitex Backend API

BASE_URL="https://orbitex-backend-976099405307.us-central1.run.app"
AUTH_URL="https://orbitex-auth-service-976099405307.us-central1.run.app"

echo "=== Testing Orbitex Backend API ==="
echo "Base URL: $BASE_URL"
echo "Auth URL: $AUTH_URL"
echo

echo "1. Testing Health Check:"
curl -s "$BASE_URL/health" | jq .
echo

echo "2. Testing Database Health Check:"
curl -s "$BASE_URL/health/db" | jq .
echo

echo "3. Testing Public Markets:"
curl -s "$BASE_URL/api/v2/public/markets" | jq .
echo

echo "4. Testing Public Currencies:"
curl -s "$BASE_URL/api/v2/public/currencies" | jq .
echo

echo "5. Testing Auth Service Health:"
curl -s "$AUTH_URL/health" | jq .
echo

echo "6. Testing Auth Service Endpoints:"
curl -s "$AUTH_URL/" | jq .
echo

echo "7. Testing Login:"
LOGIN_RESPONSE=$(curl -s -X POST "$AUTH_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"email":"superadmin@orbitex.com","password":"password"}')
echo "$LOGIN_RESPONSE" | jq .
echo

echo "8. Extracting token and testing authenticated endpoint:"
TOKEN=$(echo "$LOGIN_RESPONSE" | jq -r '.access_token')
echo "Token: $TOKEN"
echo

if [ "$TOKEN" != "null" ] && [ "$TOKEN" != "" ]; then
    echo "9. Testing Account Balances with authentication:"
    curl -s -H "Authorization: Bearer $TOKEN" "$BASE_URL/api/v2/account/balances" | jq .
    echo
    
    echo "10. Testing Account Deposits with authentication:"
    curl -s -H "Authorization: Bearer $TOKEN" "$BASE_URL/api/v2/account/deposits" | jq .
    echo
    
    echo "11. Testing Market Orders with authentication:"
    curl -s -H "Authorization: Bearer $TOKEN" "$BASE_URL/api/v2/market/orders" | jq .
    echo
else
    echo "❌ Failed to get token from login response"
fi

echo "=== API Test Complete ==="
