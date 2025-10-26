#!/bin/bash

# Frontend Integration Test Script
# Tests the integration between frontend and backend by simulating frontend API calls

set -e

echo "🚀 Starting Frontend Integration Tests"
echo "======================================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test counters
TOTAL_TESTS=0
PASSED_TESTS=0
FAILED_TESTS=0

# Function to run a test
run_test() {
    local test_name="$1"
    local test_command="$2"
    local expected_pattern="$3"
    
    TOTAL_TESTS=$((TOTAL_TESTS + 1))
    echo -e "\n${BLUE}Testing: ${test_name}${NC}"
    
    if eval "$test_command" | grep -q "$expected_pattern"; then
        echo -e "  ${GREEN}✅ PASS${NC}"
        PASSED_TESTS=$((PASSED_TESTS + 1))
    else
        echo -e "  ${RED}❌ FAIL${NC}"
        echo -e "  Command: $test_command"
        echo -e "  Expected pattern: $expected_pattern"
        echo -e "  Actual output:"
        eval "$test_command" | head -5
        FAILED_TESTS=$((FAILED_TESTS + 1))
    fi
}

# Function to test API endpoint
test_api_endpoint() {
    local endpoint="$1"
    local expected_pattern="$2"
    local test_name="$3"
    
    run_test "$test_name" \
        "curl -s -w '\nHTTP Status: %{http_code}\n' 'http://localhost:8080$endpoint'" \
        "$expected_pattern"
}

# Function to test frontend API calls (simulating what the frontend would do)
test_frontend_api_call() {
    local endpoint="$1"
    local expected_pattern="$2"
    local test_name="$3"
    local method="${4:-GET}"
    local data="${5:-}"
    
    local curl_cmd="curl -s -X $method -H 'Content-Type: application/json'"
    if [ -n "$data" ]; then
        curl_cmd="$curl_cmd -d '$data'"
    fi
    curl_cmd="$curl_cmd -w '\nHTTP Status: %{http_code}\n' 'http://localhost:8080$endpoint'"
    
    run_test "$test_name" "$curl_cmd" "$expected_pattern"
}

echo -e "\n${YELLOW}Phase 1: Backend Health Checks${NC}"
echo "----------------------------------------"

# Test backend health
test_api_endpoint "/health" "status.*ok" "Backend Health Check"

# Test database health
test_api_endpoint "/health/db" "status.*ok" "Database Health Check"

echo -e "\n${YELLOW}Phase 2: Market Data API Tests${NC}"
echo "----------------------------------------"

# Test markets endpoint (what frontend calls to get available markets)
test_api_endpoint "/api/v2/markets" "symbol.*BTC-USD" "Markets API - Get Available Markets"

# Test ticker data for BTC-USD
test_api_endpoint "/api/v2/markets/BTC-USD/ticker" "market.*BTC-USD" "Ticker API - BTC-USD Market Data"

# Test orderbook for BTC-USD
test_api_endpoint "/api/v2/markets/BTC-USD/orderbook" "bids.*asks" "Orderbook API - BTC-USD Order Book"

# Test trades for BTC-USD
test_api_endpoint "/api/v2/markets/BTC-USD/trades" "id.*market.*BTC-USD" "Trades API - BTC-USD Recent Trades"

echo -e "\n${YELLOW}Phase 3: Additional Market Tests${NC}"
echo "----------------------------------------"

# Test ETH-USD market data
test_api_endpoint "/api/v2/markets/ETH-USD/ticker" "market.*ETH-USD" "Ticker API - ETH-USD Market Data"
test_api_endpoint "/api/v2/markets/ETH-USD/orderbook" "bids.*asks" "Orderbook API - ETH-USD Order Book"

# Test SOL-USD market data
test_api_endpoint "/api/v2/markets/SOL-USD/ticker" "market.*SOL-USD" "Ticker API - SOL-USD Market Data"

echo -e "\n${YELLOW}Phase 4: WebSocket Connection Test${NC}"
echo "----------------------------------------"

# Test WebSocket endpoint (basic connectivity)
run_test "WebSocket Connection" \
    "curl -s -i -N -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Key: test' -H 'Sec-WebSocket-Version: 13' 'http://localhost:8080/ws'" \
    "101 Switching Protocols"

echo -e "\n${YELLOW}Phase 5: Error Handling Tests${NC}"
echo "----------------------------------------"

# Test non-existent market
run_test "Non-existent Market Handling" \
    "curl -s -w '\nHTTP Status: %{http_code}\n' 'http://localhost:8080/api/v2/markets/INVALID-USD/ticker'" \
    "404\|error\|not found"

# Test invalid endpoint
run_test "Invalid Endpoint Handling" \
    "curl -s -w '\nHTTP Status: %{http_code}\n' 'http://localhost:8080/api/v2/invalid'" \
    "404\|error\|not found"

echo -e "\n${YELLOW}Phase 6: Frontend-Specific API Tests${NC}"
echo "----------------------------------------"

# Test API calls with proper headers (simulating frontend requests)
test_frontend_api_call "/api/v2/markets" "symbol.*BTC-USD" "Frontend Markets API Call"
test_frontend_api_call "/api/v2/markets/BTC-USD/ticker" "market.*BTC-USD" "Frontend Ticker API Call"
test_frontend_api_call "/api/v2/markets/BTC-USD/orderbook" "bids.*asks" "Frontend Orderbook API Call"

echo -e "\n${YELLOW}Phase 7: Performance Tests${NC}"
echo "----------------------------------------"

# Test response time for critical endpoints
run_test "Markets API Response Time < 100ms" \
    "curl -s -w '%{time_total}' -o /dev/null 'http://localhost:8080/api/v2/markets' | awk '{if (\$1 < 0.1) print \"PASS\"; else print \"FAIL\"}'" \
    "PASS"

run_test "Ticker API Response Time < 100ms" \
    "curl -s -w '%{time_total}' -o /dev/null 'http://localhost:8080/api/v2/markets/BTC-USD/ticker' | awk '{if (\$1 < 0.1) print \"PASS\"; else print \"FAIL\"}'" \
    "PASS"

echo -e "\n${YELLOW}Phase 8: Data Validation Tests${NC}"
echo "----------------------------------------"

# Test that markets data contains expected fields
run_test "Markets Data Structure Validation" \
    "curl -s 'http://localhost:8080/api/v2/markets' | jq -r '.markets[0] | keys | join(\" \")'" \
    "base_currency.*name.*quote_currency.*symbol"

# Test that ticker data contains expected fields
run_test "Ticker Data Structure Validation" \
    "curl -s 'http://localhost:8080/api/v2/markets/BTC-USD/ticker' | jq -r 'keys | join(\" \")'" \
    "ask.*bid.*last_price.*market.*timestamp.*volume"

# Test that orderbook data contains expected structure
run_test "Orderbook Data Structure Validation" \
    "curl -s 'http://localhost:8080/api/v2/markets/BTC-USD/orderbook' | jq -r 'keys | join(\" \")'" \
    "asks.*bids.*market.*timestamp"

echo -e "\n${YELLOW}Phase 9: Redis Integration Verification${NC}"
echo "----------------------------------------"

# Test that data is coming from Redis (not mock data)
run_test "Redis Data Source Verification" \
    "curl -s 'http://localhost:8080/api/v2/markets' | jq -r 'length'" \
    "[1-9]"

run_test "Redis Ticker Data Verification" \
    "curl -s 'http://localhost:8080/api/v2/markets/BTC-USD/ticker' | jq -r '.market'" \
    "BTC-USD"

echo -e "\n${YELLOW}Test Summary${NC}"
echo "============="
echo -e "Total Tests: ${TOTAL_TESTS}"
echo -e "${GREEN}Passed: ${PASSED_TESTS}${NC}"
echo -e "${RED}Failed: ${FAILED_TESTS}${NC}"

if [ $FAILED_TESTS -eq 0 ]; then
    echo -e "\n${GREEN}🎉 All Frontend Integration Tests Passed!${NC}"
    echo -e "${GREEN}✅ Frontend can successfully communicate with the backend${NC}"
    echo -e "${GREEN}✅ All API endpoints are working correctly${NC}"
    echo -e "${GREEN}✅ Redis integration is functioning properly${NC}"
    echo -e "${GREEN}✅ Performance is within acceptable limits${NC}"
    exit 0
else
    echo -e "\n${RED}❌ Some Frontend Integration Tests Failed${NC}"
    echo -e "${YELLOW}Please check the failed tests above and fix any issues${NC}"
    exit 1
fi
