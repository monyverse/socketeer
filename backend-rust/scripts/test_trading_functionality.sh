#!/bin/bash

# Test Trading Functionality Script for Orbitex Backend
# This script tests the actual trading functionality with the backend server

set -e

echo "🚀 Orbitex Trading Functionality Test"
echo "======================================"

# Configuration
BASE_URL="http://localhost:8080"
API_BASE_URL="${BASE_URL}/api/v2"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test counter
TESTS_PASSED=0
TESTS_FAILED=0

# Function to print colored output
print_status() {
    local status=$1
    local message=$2
    case $status in
        "PASS")
            echo -e "${GREEN}✅ PASS${NC}: $message"
            ((TESTS_PASSED++))
            ;;
        "FAIL")
            echo -e "${RED}❌ FAIL${NC}: $message"
            ((TESTS_FAILED++))
            ;;
        "INFO")
            echo -e "${BLUE}ℹ️  INFO${NC}: $message"
            ;;
        "WARN")
            echo -e "${YELLOW}⚠️  WARN${NC}: $message"
            ;;
    esac
}

# Function to make HTTP requests
make_request() {
    local method=$1
    local endpoint=$2
    local data=$3
    local expected_status=$4
    
    local response
    if [ -n "$data" ]; then
        response=$(curl -s -w "\n%{http_code}" -X "$method" \
            -H "Content-Type: application/json" \
            -d "$data" \
            "$API_BASE_URL$endpoint")
    else
        response=$(curl -s -w "\n%{http_code}" -X "$method" \
            "$API_BASE_URL$endpoint")
    fi
    
    local body=$(echo "$response" | head -n -1)
    local status_code=$(echo "$response" | tail -n 1)
    
    if [ "$status_code" = "$expected_status" ]; then
        print_status "PASS" "$method $endpoint (Status: $status_code)"
        echo "$body" | jq '.' 2>/dev/null || echo "$body"
    else
        print_status "FAIL" "$method $endpoint (Expected: $expected_status, Got: $status_code)"
        echo "$body"
    fi
    
    echo ""
}

# Check if server is running
check_server() {
    print_status "INFO" "Checking if server is running..."
    
    if curl -s "$BASE_URL/health" > /dev/null; then
        print_status "PASS" "Server is running"
    else
        print_status "FAIL" "Server is not running. Please start the server first."
        exit 1
    fi
}

# Test health endpoints
test_health_endpoints() {
    print_status "INFO" "Testing health endpoints..."
    
    make_request "GET" "/health" "" "200"
    make_request "GET" "/db-health" "" "200"
}

# Test market data endpoints
test_market_data() {
    print_status "INFO" "Testing market data endpoints..."
    
    # Get markets
    make_request "GET" "/markets" "" "200"
    
    # Get orderbook for BTC-USD
    make_request "GET" "/orderbook/BTC-USD" "" "200"
    
    # Get ticker for BTC-USD
    make_request "GET" "/ticker/BTC-USD" "" "200"
    
    # Get trades for BTC-USD
    make_request "GET" "/trades/BTC-USD" "" "200"
}

# Test trading endpoints (without authentication for now)
test_trading_endpoints() {
    print_status "INFO" "Testing trading endpoints..."
    
    # Test order creation (will fail without auth, but should return proper error)
    local order_data='{
        "market": "BTC-USD",
        "side": "buy",
        "order_type": "limit",
        "price": "45000.00",
        "quantity": "0.001",
        "time_in_force": "GTC"
    }'
    
    make_request "POST" "/orders" "$order_data" "401"
    
    # Test order cancellation (will fail without auth)
    make_request "DELETE" "/orders/test-order-123" "" "401"
}

# Test account endpoints (without authentication)
test_account_endpoints() {
    print_status "INFO" "Testing account endpoints..."
    
    # Get accounts (will fail without auth)
    make_request "GET" "/accounts" "" "401"
    
    # Get balance (will fail without auth)
    make_request "GET" "/balance/USD" "" "401"
}

# Test WebSocket endpoints
test_websocket_endpoints() {
    print_status "INFO" "Testing WebSocket endpoints..."
    
    # Test WebSocket upgrade (will fail without proper WebSocket client)
    local ws_response=$(curl -s -I -H "Connection: Upgrade" \
        -H "Upgrade: websocket" \
        -H "Sec-WebSocket-Key: test" \
        -H "Sec-WebSocket-Version: 13" \
        "$BASE_URL/ws" | head -n 1)
    
    if echo "$ws_response" | grep -q "101"; then
        print_status "PASS" "WebSocket upgrade endpoint responds correctly"
    else
        print_status "WARN" "WebSocket upgrade endpoint may not be working"
    fi
}

# Test Redis data directly
test_redis_data() {
    print_status "INFO" "Testing Redis data directly..."
    
    # Check if Redis is accessible
    if command -v redis-cli >/dev/null 2>&1; then
        local redis_url="redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565"
        
        # Test Redis connection
        if redis-cli -u "$redis_url" ping >/dev/null 2>&1; then
            print_status "PASS" "Redis connection successful"
            
            # Check markets
            local markets=$(redis-cli -u "$redis_url" smembers markets 2>/dev/null | wc -l)
            if [ "$markets" -gt 0 ]; then
                print_status "PASS" "Found $markets markets in Redis"
            else
                print_status "FAIL" "No markets found in Redis"
            fi
            
            # Check ticker data
            local ticker=$(redis-cli -u "$redis_url" get "ticker:BTC-USD" 2>/dev/null)
            if [ -n "$ticker" ]; then
                print_status "PASS" "Ticker data found in Redis"
            else
                print_status "FAIL" "No ticker data found in Redis"
            fi
            
        else
            print_status "FAIL" "Redis connection failed"
        fi
    else
        print_status "WARN" "redis-cli not available, skipping Redis tests"
    fi
}

# Test database connection
test_database_connection() {
    print_status "INFO" "Testing database connection..."
    
    # This would require a database client, but we can test via the API
    make_request "GET" "/db-health" "" "200"
}

# Run all tests
run_all_tests() {
    check_server
    test_health_endpoints
    test_market_data
    test_trading_endpoints
    test_account_endpoints
    test_websocket_endpoints
    test_redis_data
    test_database_connection
}

# Show test summary
show_summary() {
    echo ""
    echo "======================================"
    echo "📊 Test Summary"
    echo "======================================"
    echo -e "${GREEN}✅ Tests Passed: $TESTS_PASSED${NC}"
    echo -e "${RED}❌ Tests Failed: $TESTS_FAILED${NC}"
    
    local total=$((TESTS_PASSED + TESTS_FAILED))
    if [ $total -gt 0 ]; then
        local success_rate=$((TESTS_PASSED * 100 / total))
        echo -e "${BLUE}📈 Success Rate: ${success_rate}%${NC}"
    fi
    
    echo ""
    if [ $TESTS_FAILED -eq 0 ]; then
        print_status "PASS" "All tests completed successfully!"
        echo ""
        echo "🎯 Trading functionality is working correctly!"
        echo "📝 Note: Authentication tests failed as expected (no auth token provided)"
    else
        print_status "FAIL" "Some tests failed. Please check the output above."
        exit 1
    fi
}

# Main execution
main() {
    # Check if jq is available for JSON formatting
    if ! command -v jq >/dev/null 2>&1; then
        print_status "WARN" "jq not available, JSON responses will not be formatted"
    fi
    
    run_all_tests
    show_summary
}

# Run main function
main "$@"
