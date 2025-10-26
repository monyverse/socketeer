#!/bin/bash

# Orbitex Complete Startup Script
# This script starts all services: Backend, Frontend, and Admin Dashboard

set -e

echo "🚀 Starting Complete Orbitex Platform..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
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

print_header() {
    echo -e "${PURPLE}[HEADER]${NC} $1"
}

# Check if we're in the right directory
if [ ! -f "orbitex-clean/Gemfile" ] || [ ! -f "frontend/package.json" ]; then
    print_error "Please run this script from the OrbitexExchange root directory"
    exit 1
fi

print_header "Starting Orbitex Complete Platform..."

# Start Orbisigner OAuth
print_status "Step 1/5: Starting Orbisigner OAuth Service..."
./start-orbisigner.sh
if [ $? -ne 0 ]; then
    print_error "Orbisigner startup failed!"
    exit 1
fi

# Wait a bit for Orbisigner to fully initialize
sleep 3

# Start Socketeer WebSocket
print_status "Step 2/5: Starting Socketeer WebSocket Service..."
./start-socketeer.sh
if [ $? -ne 0 ]; then
    print_warning "Socketeer startup failed, continuing without WebSocket service..."
    print_status "You can start Socketeer manually later with: ./start-socketeer.sh"
fi

# Wait a bit for Socketeer to fully initialize
sleep 3

# Start Backend
print_status "Step 3/5: Starting Backend Services..."
./start-backend.sh
if [ $? -ne 0 ]; then
    print_error "Backend startup failed!"
    exit 1
fi

# Wait a bit for backend to fully initialize
sleep 3

# Start Frontend
print_status "Step 4/5: Starting Frontend..."
./start-frontend.sh
if [ $? -ne 0 ]; then
    print_error "Frontend startup failed!"
    exit 1
fi

# Wait a bit for frontend to fully initialize
sleep 3

# Start Admin Dashboard (optional)
print_status "Step 5/5: Starting Admin Dashboard..."
if [ -f "admin-dashboard/package.json" ]; then
    cd admin-dashboard
    if [ ! -d "node_modules" ]; then
        print_status "Installing admin dashboard dependencies..."
        bun install
    fi
    
    nohup bun run dev > ../admin-dashboard.log 2>&1 &
    ADMIN_PID=$!
    print_success "Admin dashboard started (PID: $ADMIN_PID)"
    echo $ADMIN_PID > ../admin-dashboard.pid
    echo "Admin Dashboard PID: $ADMIN_PID" >> ../pids.txt
    cd ..
else
    print_warning "Admin dashboard not found. Skipping..."
fi

print_success "🎉 Complete Orbitex Platform is now running!"
echo ""
print_header "🌐 Service URLs:"
print_status "• Frontend: http://localhost:3000"
print_status "• Trade Page: http://localhost:3000/trade"
print_status "• Backend API: http://localhost:3333"
print_status "• Orbisigner OAuth: http://localhost:3330"
print_status "• Socketeer WebSocket: ws://localhost:8081"
print_status "• Admin Dashboard: http://localhost:5001 (if started)"
echo ""
print_header "📋 Management Commands:"
print_status "• Stop all: ./stop-all.sh"
print_status "• View logs: tail -f backend.log frontend.log"
print_status "• Check status: ./status.sh"
echo ""
print_header "🔑 Authentication:"
print_status "• Demo user: john@orbisigner.io"
print_status "• JWT token is automatically handled by the frontend"
print_status "• No manual token management needed!"
echo ""
print_success "Ready to trade! 🚀"
