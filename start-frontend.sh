#!/bin/bash

# Orbitex Frontend Startup Script
# This script automates the frontend startup process

set -e

echo "🚀 Starting Orbitex Frontend..."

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
if [ ! -f "frontend/package.json" ]; then
    print_error "Please run this script from the OrbitexExchange root directory"
    exit 1
fi

# Kill any existing frontend processes
print_status "Stopping existing frontend services..."
pkill -f "next dev" 2>/dev/null || true
pkill -f "npm run dev" 2>/dev/null || true

# Start the frontend
print_status "Starting Orbitex frontend..."
cd frontend

# Check if node_modules exists
if [ ! -d "node_modules" ]; then
    print_status "Installing dependencies..."
    npm install
fi

# Start the development server
nohup npm run dev > ../frontend.log 2>&1 &
FRONTEND_PID=$!
print_success "Frontend server started (PID: $FRONTEND_PID)"

# Wait for frontend to start
print_status "Waiting for frontend to start..."
sleep 8

# Test if frontend is running
for i in {1..10}; do
    if curl -s http://localhost:3000 >/dev/null 2>&1; then
        print_success "Frontend is running on http://localhost:3000"
        break
    fi
    if [ $i -eq 10 ]; then
        print_error "Frontend failed to start. Check frontend.log for details."
        exit 1
    fi
    sleep 2
done

# Save PID for cleanup
echo $FRONTEND_PID > ../frontend.pid
echo "Frontend PID: $FRONTEND_PID" >> ../pids.txt

print_success "🎉 Orbitex Frontend is now running!"
print_status "Frontend URL: http://localhost:3000"
print_status "Trade Page: http://localhost:3000/trade"
print_status "Logs: frontend.log"
print_status "To stop: ./stop-frontend.sh"

cd ..
