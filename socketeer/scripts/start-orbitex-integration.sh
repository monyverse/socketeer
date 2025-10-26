#!/bin/bash

# Socketeer Orbitex Integration Startup Script

set -e

echo "🚀 Starting Socketeer for Orbitex Integration..."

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

# Check if we're in the socketeer directory
if [ ! -f "go.mod" ] || [ ! -d "cmd/socketeer" ]; then
    print_error "Please run this script from the socketeer directory"
    exit 1
fi

# Load environment variables
if [ -f "config/orbitex.env" ]; then
    print_status "Loading Orbitex configuration..."
    export $(cat config/orbitex.env | grep -v '^#' | xargs)
    print_success "Configuration loaded"
else
    print_warning "No orbitex.env file found, using defaults"
fi

# Check if RabbitMQ is running
print_status "Checking RabbitMQ connection..."
if command -v nc >/dev/null 2>&1; then
    if nc -z ${RABBITMQ_HOST:-localhost} ${RABBITMQ_PORT:-5672}; then
        print_success "RabbitMQ is accessible"
    else
        print_warning "RabbitMQ is not accessible at ${RABBITMQ_HOST:-localhost}:${RABBITMQ_PORT:-5672}"
        print_status "Starting RabbitMQ with Docker..."
        docker run -d --name orbitex-rabbitmq -p 5672:5672 -p 15672:15672 rabbitmq:3.12-management
        sleep 10
    fi
fi

# Build the socketeer binary
print_status "Building Socketeer..."
if go build -o socketeer ./cmd/socketeer; then
    print_success "Socketeer built successfully"
else
    print_error "Failed to build Socketeer"
    exit 1
fi

# Create necessary directories
mkdir -p logs
mkdir -p config

# Set default environment variables if not set
export SOCKETEER_HOST=${SOCKETEER_HOST:-"0.0.0.0"}
export SOCKETEER_PORT=${SOCKETEER_PORT:-"8081"}
export RABBITMQ_HOST=${RABBITMQ_HOST:-"localhost"}
export RABBITMQ_PORT=${RABBITMQ_PORT:-"5672"}
export RABBITMQ_USER=${RABBITMQ_USER:-"orbitex"}
export RABBITMQ_PASSWORD=${RABBITMQ_PASSWORD:-"orbitex123"}
export LOG_LEVEL=${LOG_LEVEL:-"info"}

# Display configuration
print_status "Socketeer Configuration:"
echo "  WebSocket Server: ${SOCKETEER_HOST}:${SOCKETEER_PORT}"
echo "  RabbitMQ: ${RABBITMQ_HOST}:${RABBITMQ_PORT}"
echo "  Log Level: ${LOG_LEVEL}"
echo "  Metrics Port: 4242"

# Start Socketeer
print_status "Starting Socketeer WebSocket server..."
print_success "Socketeer is now running!"
print_status "WebSocket endpoint: ws://${SOCKETEER_HOST}:${SOCKETEER_PORT}"
print_status "Metrics endpoint: http://${SOCKETEER_HOST}:4242/metrics"
print_status "Press Ctrl+C to stop"

# Run socketeer with logging
./socketeer 2>&1 | tee logs/socketeer.log
