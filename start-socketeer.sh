#!/bin/bash

# Orbitex Socketeer WebSocket Startup Script
# This script starts the Socketeer WebSocket service on port 8081

set -e

echo "🚀 Starting Socketeer WebSocket Service..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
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

# Check if we're in the right directory
if [ ! -f "socketeer/go.mod" ]; then
    print_error "Please run this script from the OrbitexExchange root directory"
    exit 1
fi

# Kill any existing Socketeer processes
print_status "Stopping existing Socketeer services..."
pkill -f "socketeer" 2>/dev/null || true
pkill -f "go.*socketeer" 2>/dev/null || true

# Start Socketeer WebSocket service
print_status "Starting Socketeer WebSocket service on port 8081..."
cd socketeer

# Check if Go is installed
if ! command -v go &> /dev/null; then
    print_error "Go is not installed. Please install Go to run Socketeer."
    exit 1
fi

# Check if dependencies are installed
if [ ! -d "vendor" ]; then
    print_status "Installing Socketeer dependencies..."
    # Try to download modules, but don't fail if network is unavailable
    go mod download 2>/dev/null || print_warning "Network unavailable, using existing modules"
    go mod vendor 2>/dev/null || print_warning "Vendor directory creation failed, continuing anyway"
fi

# Start the Socketeer service
print_status "Starting Socketeer with offline mode..."
# Run the main socketeer binary if it exists, otherwise build and run
if [ -f "socketeer" ]; then
    nohup ./socketeer -ws-addr :8081 > ../socketeer.log 2>&1 &
else
    nohup go run cmd/socketeer/socketeer.go -ws-addr :8081 > ../socketeer.log 2>&1 &
fi
SOCKETEER_PID=$!
print_success "Socketeer WebSocket service started (PID: $SOCKETEER_PID)"

# Wait for service to start
print_status "Waiting for Socketeer to start..."
sleep 5

# Test if Socketeer is running
for i in {1..10}; do
    if curl -s http://localhost:8081/health >/dev/null 2>&1; then
        print_success "Socketeer WebSocket is running on ws://localhost:8081"
        break
    fi
    if [ $i -eq 10 ]; then
        print_error "Socketeer failed to start. Check socketeer.log for details."
        exit 1
    fi
    sleep 2
done

# Save PID for cleanup
echo $SOCKETEER_PID > ../socketeer.pid
echo "Socketeer PID: $SOCKETEER_PID" >> ../pids.txt

print_success "🎉 Socketeer WebSocket Service is now running!"
print_status "WebSocket URL: ws://localhost:8081"
print_status "Health Check: http://localhost:8081/health"
print_status "Logs: socketeer.log"
print_status "To stop: ./stop-socketeer.sh"

cd ..
