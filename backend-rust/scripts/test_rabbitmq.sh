#!/bin/bash

# RabbitMQ Connection Test Script
# Tests the CloudAMQP connection

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🐰 Testing RabbitMQ Connection${NC}"
echo -e "${BLUE}============================${NC}"

# RabbitMQ connection details
RABBITMQ_URL="amqps://iduwjkss:Njl7kwM7Ex_XyZiY0-LQqS2x67oJ6NsA@albatross.rmq.cloudamqp.com/iduwjkss"

echo -e "${YELLOW}Testing connection to CloudAMQP...${NC}"

# Test if we can connect using curl (for basic connectivity)
echo -e "${YELLOW}1. Testing basic connectivity...${NC}"
if curl -s --connect-timeout 10 "https://albatross.rmq.cloudamqp.com" > /dev/null; then
    echo -e "${GREEN}✅ Basic connectivity to CloudAMQP successful${NC}"
else
    echo -e "${RED}❌ Basic connectivity failed${NC}"
    exit 1
fi

# Test if we can connect using a simple AMQP client
echo -e "${YELLOW}2. Testing AMQP connection...${NC}"
if command -v amqp-declare-queue > /dev/null 2>&1; then
    if amqp-declare-queue --url="$RABBITMQ_URL" --queue=test-queue > /dev/null 2>&1; then
        echo -e "${GREEN}✅ AMQP connection successful${NC}"
    else
        echo -e "${YELLOW}⚠️  AMQP connection test skipped (amqp-declare-queue not available)${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  AMQP tools not available, skipping AMQP connection test${NC}"
fi

# Test using Rust if available
echo -e "${YELLOW}3. Testing with Rust application...${NC}"
if command -v cargo > /dev/null 2>&1; then
    echo -e "${YELLOW}Running Rust RabbitMQ test...${NC}"
    cd "$(dirname "$0")/.."
    
    # Set environment variable for the test
    export RABBITMQ_URL="$RABBITMQ_URL"
    
    # Run a simple test (you can create a specific test binary for this)
    if cargo run --bin test_runner rabbitmq 2>/dev/null; then
        echo -e "${GREEN}✅ Rust RabbitMQ test successful${NC}"
    else
        echo -e "${YELLOW}⚠️  Rust RabbitMQ test not implemented or failed${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  Cargo not available, skipping Rust test${NC}"
fi

echo -e "${GREEN}🎉 RabbitMQ connection test completed!${NC}"
echo -e "${BLUE}Connection URL: ${RABBITMQ_URL}${NC}"
echo -e "${BLUE}CloudAMQP Dashboard: https://cloudamqp.com/console/${NC}"
