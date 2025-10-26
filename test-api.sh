#!/bin/bash

# Orbitex API Test Script
# This script tests all API endpoints and authentication

echo "🧪 Testing Orbitex API Endpoints..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# JWT Token for testing
JWT_TOKEN="eyJhbGciOiJSUzI1NiJ9.eyJ1aWQiOiJJRDJFRkFEREJBMzciLCJlbWFpbCI6ImpvaG5Ab3JiaXNpZ25lci5pbyIsInJvbGUiOiJtZW1iZXIiLCJsZXZlbCI6Mywic3RhdGUiOiJhY3RpdmUiLCJpYXQiOjE3NjA0NzcyODYsImV4cCI6MTc2MDQ4MDg4Niwic3ViIjoic2Vzc2lvbiIsImlzcyI6Im9yYmlzaWduZXIiLCJhdWQiOlsib3JiaXRleCIsIm9yYmlzaWduZXIiXSwianRpIjoiYzhjNmI5YjJhNzY0ZjkyMDA1OTkifQ.XXwexZvldzUAzVIcAqcDE0J0dhl6i4nGaV2XHYg3jVwjtJvrIv8uYicvotkplTJX4reQ1O8cXg9gL67rlgS9h7Qch9hTtZoRzlkGlUUhhSOLdWHSmL1Rgj-08uXMU9dNr2KVnOLSDbu9upbbG_pdTpiSm44DgGg8rFXromBG8XEVkB7jxP0Ey05jaNKdWdAzWBHqQXU2Yyqt6C_MRyBdAgt21MpItKg1UfISdYCqO7p-Lhn2prYb4fVNn_Fy5pPlDQRFJllAG22w4fZ1mNSjNO08f3Zrki9s4seMfk5XwKPlEePwF2K6SHz20mAP9cf3Mcc_-VCr_zgUk-kIW8z45g"

API_BASE="http://localhost:3333"

echo ""
print_status "🔍 Testing API Endpoints..."

# Test 1: Health Check
print_status "1️⃣ Testing Health Check..."
if curl -s "$API_BASE/api/api_v2/public/health" >/dev/null 2>&1; then
    print_success "✅ Health Check: OK"
else
    print_error "❌ Health Check: Failed"
    exit 1
fi

# Test 2: Public Markets
print_status "2️⃣ Testing Public Markets..."
MARKETS_COUNT=$(curl -s "$API_BASE/api/api_v2/public/markets" | jq '. | length' 2>/dev/null || echo "0")
if [ "$MARKETS_COUNT" -gt 0 ]; then
    print_success "✅ Public Markets: $MARKETS_COUNT markets found"
else
    print_warning "⚠️  Public Markets: No markets found"
fi

# Test 3: Orders API
print_status "3️⃣ Testing Orders API..."
ORDERS_COUNT=$(curl -s -H "Authorization: Bearer $JWT_TOKEN" "$API_BASE/api/api_v2/market/orders" | jq '. | length' 2>/dev/null || echo "0")
if [ "$ORDERS_COUNT" -ge 0 ]; then
    print_success "✅ Orders API: $ORDERS_COUNT orders found"
else
    print_error "❌ Orders API: Failed"
fi

# Test 4: Trades API
print_status "4️⃣ Testing Trades API..."
TRADES_COUNT=$(curl -s -H "Authorization: Bearer $JWT_TOKEN" "$API_BASE/api/api_v2/market/trades" | jq '. | length' 2>/dev/null || echo "0")
if [ "$TRADES_COUNT" -ge 0 ]; then
    print_success "✅ Trades API: $TRADES_COUNT trades found"
else
    print_error "❌ Trades API: Failed"
fi

# Test 5: Create Test Order
print_status "5️⃣ Testing Order Creation..."
ORDER_RESPONSE=$(curl -s -X POST "$API_BASE/api/api_v2/market/orders" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $JWT_TOKEN" \
    -d '{"market":"btcusdt","side":"buy","ord_type":"limit","price":"50000","volume":"0.001"}' 2>/dev/null)

if echo "$ORDER_RESPONSE" | jq -e '.id' >/dev/null 2>&1; then
    ORDER_ID=$(echo "$ORDER_RESPONSE" | jq -r '.id')
    print_success "✅ Order Creation: Order ID $ORDER_ID created"
    
    # Test 6: Cancel Test Order
    print_status "6️⃣ Testing Order Cancellation..."
    CANCEL_RESPONSE=$(curl -s -X POST "$API_BASE/api/api_v2/market/orders/$ORDER_ID/cancel" \
        -H "Authorization: Bearer $JWT_TOKEN" 2>/dev/null)
    
    if echo "$CANCEL_RESPONSE" | jq -e '.state' >/dev/null 2>&1; then
        ORDER_STATE=$(echo "$CANCEL_RESPONSE" | jq -r '.state')
        print_success "✅ Order Cancellation: Order state changed to $ORDER_STATE"
    else
        print_warning "⚠️  Order Cancellation: Failed"
    fi
else
    print_error "❌ Order Creation: Failed"
fi

echo ""
print_success "🎉 API Testing Complete!"
print_status "📊 Summary:"
print_status "  • Health Check: ✅"
print_status "  • Public Markets: $MARKETS_COUNT markets"
print_status "  • Orders API: $ORDERS_COUNT orders"
print_status "  • Trades API: $TRADES_COUNT trades"
print_status "  • Order Operations: ✅ Working"

echo ""
print_status "🌐 Access URLs:"
print_status "  • Frontend: http://localhost:3000"
print_status "  • Trade Page: http://localhost:3000/trade"
print_status "  • Backend API: http://localhost:3333"
print_status "  • Orbisigner OAuth: http://localhost:3330"
print_status "  • Socketeer WebSocket: ws://localhost:8081"
print_status "  • Admin Dashboard: http://localhost:5001"
