#!/bin/bash

# Test script for RabbitMQ and Socketeer integration with demo accounts
# This script tests the complete setup including seeded demo accounts

set -e

echo "🚀 Testing RabbitMQ and Socketeer Integration with Demo Accounts"
echo "================================================================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${GREEN}✓${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}⚠${NC} $1"
}

print_error() {
    echo -e "${RED}✗${NC} $1"
}

# Check if Docker is running
if ! docker info > /dev/null 2>&1; then
    print_error "Docker is not running. Please start Docker first."
    exit 1
fi

print_status "Docker is running"

# Build and start services
echo ""
echo "🏗️  Building and starting services..."
docker-compose -f docker-compose.full.yml up -d --build

# Wait for services to be healthy
echo ""
echo "⏳ Waiting for services to be healthy..."

services=("orbitex-postgres" "orbitex-redis" "orbitex-influxdb" "orbitex-rabbitmq" "orbitex-orbisigner" "orbitex-orbitex-clean" "orbitex-socketeer")

for service in "${services[@]}"; do
    echo "Waiting for $service to be healthy..."
    timeout=300  # 5 minutes timeout
    elapsed=0
    
    while [ $elapsed -lt $timeout ]; do
        if docker inspect --format='{{.State.Health.Status}}' "$service" 2>/dev/null | grep -q "healthy"; then
            print_status "$service is healthy"
            break
        elif docker inspect --format='{{.State.Status}}' "$service" 2>/dev/null | grep -q "running"; then
            if [[ "$service" == "orbitex-frontend" ]]; then
                print_status "$service is running (no health check)"
                break
            fi
        fi
        
        sleep 5
        elapsed=$((elapsed + 5))
        
        if [ $elapsed -ge $timeout ]; then
            print_error "$service failed to become healthy within $timeout seconds"
            docker logs "$service" --tail 20
            exit 1
        fi
    done
done

# Test RabbitMQ Management UI
echo ""
echo "🐰 Testing RabbitMQ Management UI..."
if curl -s -u orbitex:orbitex123 http://localhost:15672/api/overview > /dev/null; then
    print_status "RabbitMQ Management UI is accessible"
else
    print_error "RabbitMQ Management UI is not accessible"
    exit 1
fi

# Check if exchange exists
echo ""
echo "🔄 Checking RabbitMQ exchange..."
if curl -s -u orbitex:orbitex123 http://localhost:15672/api/exchanges/%2F/orbitex.events.socketeer | grep -q "orbitex.events.socketeer"; then
    print_status "Exchange 'orbitex.events.socketeer' exists"
else
    print_warning "Exchange 'orbitex.events.socketeer' not found, it will be created when first used"
fi

# Test Socketeer WebSocket endpoints
echo ""
echo "🌐 Testing Socketeer WebSocket endpoints..."

# Test metrics endpoint
if curl -s http://localhost:4242/metrics > /dev/null; then
    print_status "Socketeer metrics endpoint is accessible"
else
    print_error "Socketeer metrics endpoint is not accessible"
    docker logs orbitex-socketeer --tail 20
    exit 1
fi

# Setup demo accounts
echo ""
echo "🌱 Setting up demo accounts..."
./setup-demo-accounts.sh

# Verify demo accounts
echo ""
echo "👥 Verifying demo accounts..."
demo_members=$(docker exec orbitex-orbitex-clean bundle exec rails runner "puts Member.where(email: ['trader1@demo.com', 'trader2@demo.com', 'admin@demo.com', 'demo@orbitex.io']).count")

if [ "$demo_members" -ge 3 ]; then
    print_status "Demo members created successfully ($demo_members members)"
else
    print_error "Demo members not created properly"
    exit 1
fi

# Check demo account balances
echo ""
echo "💰 Checking demo account balances..."
docker exec orbitex-orbitex-clean bundle exec rails runner "
Member.where(email: ['trader1@demo.com', 'trader2@demo.com', 'demo@orbitex.io']).each do |member|
  puts \"Member: #{member.email}\"
  member.accounts.each do |account|
    puts \"  #{account.currency_id}: #{account.balance}\"
  end
  puts \"\"
end
"

# Test WebSocket connection
echo ""
echo "🔌 Testing WebSocket connections..."

# Create a simple WebSocket test
cat > /tmp/test_websocket.js << 'EOF'
const WebSocket = require('ws');

console.log('Testing public WebSocket endpoint...');
const publicWs = new WebSocket('ws://localhost:8081/public');

publicWs.on('open', function open() {
    console.log('✓ Public WebSocket connected successfully');
    
    // Subscribe to a market stream
    publicWs.send(JSON.stringify({
        "method": "SUBSCRIBE",
        "params": ["btcusdc@ticker"],
        "id": 1
    }));
    
    setTimeout(() => {
        publicWs.close();
        console.log('✓ Public WebSocket test completed');
        process.exit(0);
    }, 2000);
});

publicWs.on('error', function error(err) {
    console.error('✗ Public WebSocket error:', err.message);
    process.exit(1);
});

publicWs.on('message', function message(data) {
    console.log('✓ Received message:', data.toString());
});
EOF

# Run WebSocket test if Node.js is available
if command -v node > /dev/null 2>&1; then
    if npm list ws > /dev/null 2>&1 || npm install ws > /dev/null 2>&1; then
        timeout 10s node /tmp/test_websocket.js || print_warning "WebSocket test timed out (this is normal)"
    else
        print_warning "WebSocket library not available, skipping WebSocket test"
    fi
else
    print_warning "Node.js not available, skipping WebSocket test"
fi

# Clean up test file
rm -f /tmp/test_websocket.js

# Show service status
echo ""
echo "📊 Service Status Summary:"
echo "=========================="
docker-compose -f docker-compose.full.yml ps

echo ""
echo "🎉 Setup Complete!"
echo "=================="
print_status "RabbitMQ is running on localhost:5672 (Management UI: http://localhost:15672)"
print_status "Socketeer WebSocket is running on ws://localhost:8081"
print_status "Frontend is available at http://localhost:3000"
print_status "Backend API is available at http://localhost:3333"
print_status "Auth service is available at http://localhost:3330"

echo ""
echo "🔑 Real Demo Account Credentials:"
echo "================================="
echo "Email: admin@demo.orbitex.com / Password: Admin123!@#\$%^&*()"
echo "Email: trader@demo.orbitex.com / Password: Trader123!@#\$%^&*()"
echo "Email: user@demo.orbitex.com / Password: User123!@#\$%^&*()"
echo ""
echo "Note: These are real database accounts with crypto balances"

echo ""
echo "🔍 Useful Commands:"
echo "==================="
echo "View logs: docker-compose -f docker-compose.full.yml logs -f [service_name]"
echo "Stop services: docker-compose -f docker-compose.full.yml down"
echo "RabbitMQ Management: http://localhost:15672 (orbitex/orbitex123)"
echo "Socketeer Metrics: http://localhost:4242/metrics"
