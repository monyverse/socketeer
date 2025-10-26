#!/bin/bash

# Orbitex Socketeer WebSocket Shutdown Script
# This script stops the Socketeer WebSocket service

echo "🛑 Stopping Socketeer WebSocket Service..."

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

# Stop Socketeer services
print_status "Stopping Socketeer WebSocket service..."
pkill -f "socketeer" 2>/dev/null || true
pkill -f "go.*socketeer" 2>/dev/null || true

# Clean up PID files
if [ -f "socketeer.pid" ]; then
    SOCKETEER_PID=$(cat socketeer.pid)
    kill $SOCKETEER_PID 2>/dev/null || true
    rm -f socketeer.pid
fi

print_success "✅ Socketeer WebSocket service stopped!"
print_status "Log file preserved: socketeer.log"
