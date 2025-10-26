#!/bin/bash

# Orbitex Backend Startup Script
# This script automates the backend startup process

set -e

echo "🚀 Starting Orbitex Backend Services..."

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
if [ ! -f "orbitex-clean/Gemfile" ]; then
    print_error "Please run this script from the OrbitexExchange root directory"
    exit 1
fi

# Kill any existing processes
print_status "Stopping existing services..."
pkill -f puma 2>/dev/null || true
pkill -f "ruby.*orbitex" 2>/dev/null || true
pkill -f "bundle exec" 2>/dev/null || true

# Start RabbitMQ (if not running)
print_status "Checking RabbitMQ..."
if ! pgrep -f rabbitmq >/dev/null; then
    print_warning "RabbitMQ not running. Starting RabbitMQ..."
    brew services start rabbitmq 2>/dev/null || {
        print_warning "Could not start RabbitMQ via brew. Please start RabbitMQ manually."
    }
    sleep 3
fi

# Start the matching engine workers
print_status "Starting matching engine workers..."
cd orbitex-clean
if [ -f "start_workers.rb" ]; then
    nohup bundle exec ruby start_workers.rb > ../matching-engine.log 2>&1 &
    print_success "Matching engine workers started (PID: $!)"
else
    print_warning "start_workers.rb not found. Skipping matching engine."
fi

# Start the main backend server
print_status "Starting Orbitex backend server..."
nohup bundle exec puma -p 3333 > ../backend.log 2>&1 &
BACKEND_PID=$!
print_success "Backend server started (PID: $BACKEND_PID)"

# Wait for server to start
print_status "Waiting for backend to start..."
sleep 5

# Test if backend is running
for i in {1..10}; do
    if curl -s http://localhost:3333/api/api_v2/public/health >/dev/null 2>&1; then
        print_success "Backend is running on http://localhost:3333"
        break
    fi
    if [ $i -eq 10 ]; then
        print_error "Backend failed to start. Check backend.log for details."
        exit 1
    fi
    sleep 2
done

# Save PIDs for cleanup
echo $BACKEND_PID > ../backend.pid
echo "Backend PID: $BACKEND_PID" > ../pids.txt

print_success "🎉 Orbitex Backend is now running!"
print_status "Backend URL: http://localhost:3333"
print_status "Logs: backend.log"
print_status "Matching Engine Logs: matching-engine.log"
print_status "To stop: ./stop-backend.sh"

cd ..
