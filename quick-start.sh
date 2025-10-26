#!/bin/bash

# Orbitex Quick Start Script
# This script provides a simple one-command startup with authentication

echo "🚀 Orbitex Quick Start - Complete Platform Setup"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
NC='\033[0m' # No Color

print_header() {
    echo -e "${PURPLE}[HEADER]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_header "🎯 Starting Complete Orbitex Platform..."

# Start all services
./start-all.sh

if [ $? -eq 0 ]; then
    echo ""
    print_success "🎉 Orbitex Platform is Ready!"
    echo ""
    print_header "🔑 Authentication Setup:"
    print_status "• Demo user is automatically configured"
    print_status "• JWT tokens are handled automatically"
    print_status "• No manual authentication needed!"
    echo ""
    print_header "🌐 Quick Access:"
    print_status "• Open your browser to: http://localhost:3000"
    print_status "• Go to Trade page: http://localhost:3000/trade"
    print_status "• Orbisigner OAuth: http://localhost:3330"
    print_status "• Socketeer WebSocket: ws://localhost:8081"
    print_status "• Admin Dashboard: http://localhost:5001"
    print_status "• Start trading immediately!"
    echo ""
    print_header "📋 Management:"
    print_status "• Check status: ./status.sh"
    print_status "• Test API: ./test-api.sh"
    print_status "• Stop all: ./stop-all.sh"
    echo ""
    print_success "Ready to trade! 🚀"
else
    echo ""
    print_error "❌ Startup failed. Check the logs for details."
    print_status "• Backend logs: tail -f backend.log"
    print_status "• Frontend logs: tail -f frontend.log"
    exit 1
fi
