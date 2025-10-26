#!/bin/bash

# Orbitex Orbisigner OAuth Startup Script
# This script starts the Orbisigner OAuth service on port 3330

set -e

echo "🚀 Starting Orbisigner OAuth Service..."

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
if [ ! -f "orbisigner/Gemfile" ]; then
    print_error "Please run this script from the OrbitexExchange root directory"
    exit 1
fi

# Kill any existing Orbisigner processes
print_status "Stopping existing Orbisigner services..."
pkill -f "orbisigner" 2>/dev/null || true
pkill -f "ruby.*orbisigner" 2>/dev/null || true

# Start Orbisigner OAuth service
print_status "Starting Orbisigner OAuth service on port 3330..."
cd orbisigner

# Check if bundle is installed
if [ ! -d "vendor/bundle" ]; then
    print_status "Installing Orbisigner dependencies..."
    bundle install
fi

# Start the Orbisigner service
bundle exec puma --config config/puma.rb -p 3330 > ../orbisigner.log 2>&1 &
ORBISIGNER_PID=$!
print_success "Orbisigner OAuth service started (PID: $ORBISIGNER_PID)"

# Wait for service to start
print_status "Waiting for Orbisigner to start..."
sleep 5

# Test if Orbisigner is running
for i in {1..10}; do
    if curl -s http://localhost:3330/health >/dev/null 2>&1; then
        print_success "Orbisigner OAuth is running on http://localhost:3330"
        break
    fi
    if [ $i -eq 10 ]; then
        print_error "Orbisigner failed to start. Check orbisigner.log for details."
        exit 1
    fi
    sleep 2
done

# Save PID for cleanup
echo $ORBISIGNER_PID > ../orbisigner.pid
echo "Orbisigner PID: $ORBISIGNER_PID" >> ../pids.txt

print_success "🎉 Orbisigner OAuth Service is now running!"
print_status "OAuth URL: http://localhost:3330"
print_status "Identity API: http://localhost:3330/api/v2/identity"
print_status "Logs: orbisigner.log"
print_status "To stop: ./stop-orbisigner.sh"

cd ..
