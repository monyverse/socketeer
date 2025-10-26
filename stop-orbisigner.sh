#!/bin/bash

# Orbitex Orbisigner OAuth Shutdown Script
# This script stops the Orbisigner OAuth service

echo "🛑 Stopping Orbisigner OAuth Service..."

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

# Stop Orbisigner services
print_status "Stopping Orbisigner OAuth service..."
pkill -f "orbisigner" 2>/dev/null || true
pkill -f "ruby.*orbisigner" 2>/dev/null || true

# Clean up PID files
if [ -f "orbisigner.pid" ]; then
    ORBISIGNER_PID=$(cat orbisigner.pid)
    kill $ORBISIGNER_PID 2>/dev/null || true
    rm -f orbisigner.pid
fi

print_success "✅ Orbisigner OAuth service stopped!"
print_status "Log file preserved: orbisigner.log"
