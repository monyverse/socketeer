#!/bin/bash

# Orbitex Complete Shutdown Script
# This script stops all Orbitex services

echo "🛑 Stopping All Orbitex Services..."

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

# Stop Orbisigner OAuth
print_status "Stopping Orbisigner OAuth service..."
pkill -f "orbisigner" 2>/dev/null || true
pkill -f "ruby.*orbisigner" 2>/dev/null || true

# Stop Socketeer WebSocket
print_status "Stopping Socketeer WebSocket service..."
pkill -f "socketeer" 2>/dev/null || true
pkill -f "go.*socketeer" 2>/dev/null || true

# Stop backend services
print_status "Stopping backend services..."
pkill -f puma 2>/dev/null || true
pkill -f "ruby.*orbitex" 2>/dev/null || true
pkill -f "bundle exec" 2>/dev/null || true
pkill -f "start_workers.rb" 2>/dev/null || true

# Stop frontend services
print_status "Stopping frontend services..."
pkill -f "next dev" 2>/dev/null || true
pkill -f "npm run dev" 2>/dev/null || true

# Stop admin dashboard
print_status "Stopping admin dashboard..."
pkill -f "admin-dashboard" 2>/dev/null || true

# Clean up PID files
rm -f backend.pid frontend.pid admin-dashboard.pid pids.txt 2>/dev/null || true

print_success "✅ All Orbitex services stopped!"
print_status "Log files preserved: backend.log, frontend.log, matching-engine.log"
