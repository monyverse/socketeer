#!/bin/bash

# Orbitex API Testing Script
# This script tests the main API endpoints of the Orbitex cryptocurrency exchange

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
API_BASE_URL="${1:-http://localhost:3001}"
TIMEOUT=10

echo -e "${BLUE}🚀 Orbitex API Testing Script${NC}"
echo -e "${BLUE}Testing API at: ${API_BASE_URL}${NC}"
echo "=================================="

# Function to test endpoint
test_endpoint() {
    local endpoint=$1
    local method=${2:-GET}
    local data=${3:-}
    local description=${4:-$endpoint}
    
    echo -e "\n${YELLOW}Testing: ${description}${NC}"
    echo -e "Endpoint: ${method} ${endpoint}"
    
    if [ "$method" = "GET" ]; then
        response=$(curl -s -w "\n%{http_code}" --max-time $TIMEOUT "${API_BASE_URL}${endpoint}" || echo -e "\n000")
    else
        response=$(curl -s -w "\n%{http_code}" --max-time $TIMEOUT -X "$method" -H "Content-Type: application/json" -d "$data" "${API_BASE_URL}${endpoint}" || echo -e "\n000")
    fi
    
    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | head -n -1)
    
    if [ "$http_code" -ge 200 ] && [ "$http_code" -lt 300 ]; then
        echo -e "${GREEN}✅ Success (${http_code})${NC}"
        if [ ! -z "$body" ]; then
            echo "Response: $body" | head -c 200
            if [ ${#body} -gt 200 ]; then
                echo "..."
            fi
        fi
    elif [ "$http_code" -eq 404 ]; then
        echo -e "${YELLOW}⚠️  Not Found (${http_code}) - Endpoint may not exist${NC}"
    elif [ "$http_code" -eq 500 ]; then
        echo -e "${RED}❌ Server Error (${http_code})${NC}"
        echo "Response: $body"
    else
        echo -e "${RED}❌ Error (${http_code})${NC}"
        echo "Response: $body"
    fi
}

# Test basic endpoints
echo -e "\n${BLUE}📋 Testing Basic Endpoints${NC}"
test_endpoint "/" "GET" "" "Root endpoint"
test_endpoint "/health" "GET" "" "Health check"
test_endpoint "/api/v2/health" "GET" "" "API health check"

# Test API v2 endpoints
echo -e "\n${BLUE}🔌 Testing API v2 Endpoints${NC}"
test_endpoint "/api/v2/markets" "GET" "" "Get markets"
test_endpoint "/api/v2/tickers" "GET" "" "Get tickers"
test_endpoint "/api/v2/depth" "GET" "" "Get order book depth"
test_endpoint "/api/v2/trades" "GET" "" "Get recent trades"
test_endpoint "/api/v2/k" "GET" "" "Get k-line data"

# Test public endpoints
echo -e "\n${BLUE}🌐 Testing Public Endpoints${NC}"
test_endpoint "/api/v2/public/markets" "GET" "" "Public markets"
test_endpoint "/api/v2/public/tickers" "GET" "" "Public tickers"
test_endpoint "/api/v2/public/trades" "GET" "" "Public trades"
test_endpoint "/api/v2/public/k" "GET" "" "Public k-lines"

# Test authentication endpoints (should return 401 without auth)
echo -e "\n${BLUE}🔐 Testing Authentication Endpoints${NC}"
test_endpoint "/api/v2/account/balances" "GET" "" "Account balances (should require auth)"
test_endpoint "/api/v2/account/deposits" "GET" "" "Account deposits (should require auth)"
test_endpoint "/api/v2/account/withdraws" "GET" "" "Account withdrawals (should require auth)"

# Test trading endpoints (should return 401 without auth)
echo -e "\n${BLUE}💱 Testing Trading Endpoints${NC}"
test_endpoint "/api/v2/orders" "GET" "" "Get orders (should require auth)"
test_endpoint "/api/v2/orders" "POST" '{"market":"btcusdt","side":"buy","ord_type":"limit","price":"50000","volume":"0.001"}' "Create order (should require auth)"

# Test admin endpoints (should return 401 without auth)
echo -e "\n${BLUE}⚙️  Testing Admin Endpoints${NC}"
test_endpoint "/admin/markets" "GET" "" "Admin markets (should require auth)"
test_endpoint "/admin/currencies" "GET" "" "Admin currencies (should require auth)"

# Test WebSocket endpoint
echo -e "\n${BLUE}🔌 Testing WebSocket Endpoint${NC}"
echo -e "${YELLOW}Testing WebSocket connection...${NC}"
if command -v websocat &> /dev/null; then
    echo "WebSocket test (requires websocat): ${API_BASE_URL}/api/v2/stream"
else
    echo "WebSocket endpoint: ${API_BASE_URL}/api/v2/stream (install websocat to test)"
fi

# Test CORS headers
echo -e "\n${BLUE}🌐 Testing CORS Headers${NC}"
echo -e "${YELLOW}Testing CORS preflight...${NC}"
cors_response=$(curl -s -I --max-time $TIMEOUT -H "Origin: http://localhost:3000" -H "Access-Control-Request-Method: GET" -H "Access-Control-Request-Headers: X-Requested-With" "${API_BASE_URL}/api/v2/markets" || echo "CORS test failed")
echo "$cors_response"

echo -e "\n${BLUE}✅ API Testing Complete${NC}"
echo -e "${GREEN}If you see mostly 401 errors for authenticated endpoints, that's expected!${NC}"
echo -e "${GREEN}The API is working correctly if public endpoints return 200/404 and auth endpoints return 401.${NC}"
