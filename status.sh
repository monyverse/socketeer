#!/bin/bash

# Orbitex Status Check Script
# This script checks the status of all Orbitex services

echo "🔍 Checking Orbitex Services Status..."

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

echo ""
print_status "🌐 Service Status Check:"
echo ""

# Check Backend
if curl -s http://localhost:3333/api/api_v2/public/health >/dev/null 2>&1; then
    print_success "✅ Backend API: Running on http://localhost:3333"
else
    print_error "❌ Backend API: Not running"
fi

# Check Frontend
if curl -s http://localhost:3000 >/dev/null 2>&1; then
    print_success "✅ Frontend: Running on http://localhost:3000"
else
    print_error "❌ Frontend: Not running"
fi

# Check Orbisigner OAuth
if curl -s http://localhost:3330/health >/dev/null 2>&1; then
    print_success "✅ Orbisigner OAuth: Running on http://localhost:3330"
else
    print_warning "⚠️  Orbisigner OAuth: Not running"
fi

# Check Socketeer WebSocket
if curl -s http://localhost:8081/health >/dev/null 2>&1; then
    print_success "✅ Socketeer WebSocket: Running on ws://localhost:8081"
else
    print_warning "⚠️  Socketeer WebSocket: Not running"
fi

# Check Admin Dashboard
if curl -s http://localhost:5000 >/dev/null 2>&1; then
    print_success "✅ Admin Dashboard: Running on http://localhost:5000"
else
    print_warning "⚠️  Admin Dashboard: Not running (optional)"
fi

# Check RabbitMQ
if pgrep -f rabbitmq >/dev/null; then
    print_success "✅ RabbitMQ: Running"
else
    print_warning "⚠️  RabbitMQ: Not running (may affect matching engine)"
fi

echo ""
print_status "📊 Process Information:"

# Show running processes
echo ""
print_status "Backend Processes:"
ps aux | grep -E "(puma|ruby.*orbitex|bundle exec)" | grep -v grep || echo "  No backend processes found"

echo ""
print_status "Frontend Processes:"
ps aux | grep -E "(next dev|npm run dev)" | grep -v grep || echo "  No frontend processes found"

echo ""
print_status "📋 Quick Commands:"
echo "  • Start all: ./start-all.sh"
echo "  • Stop all: ./stop-all.sh"
echo "  • View logs: tail -f backend.log frontend.log"
echo "  • Test API: ./test-api.sh"
