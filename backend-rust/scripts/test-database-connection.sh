#!/bin/bash

# Comprehensive Database Connection Test Script
# This script tests both PostgreSQL and Redis connections

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔍 Database Connection Test${NC}"
echo -e "${BLUE}========================${NC}"

# Configuration from production.toml
DATABASE_URL="postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db"
REDIS_URL="redis://10.8.45.99:6379"

echo -e "${YELLOW}📊 Configuration:${NC}"
echo "  Database URL: $DATABASE_URL"
echo "  Redis URL: $REDIS_URL"
echo ""

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Test PostgreSQL connection
echo -e "${YELLOW}🐘 Testing PostgreSQL Connection...${NC}"

if command_exists psql; then
    echo "  Using psql client..."
    
    # Extract connection details - handle password with @ symbol
    if [[ $DATABASE_URL =~ postgresql://([^:]+):([^@]+)@([^:]+):([^/]+)/(.+) ]]; then
        DB_USER="${BASH_REMATCH[1]}"
        DB_PASS="${BASH_REMATCH[2]}"
        DB_HOST="${BASH_REMATCH[3]}"
        DB_PORT="${BASH_REMATCH[4]}"
        DB_NAME="${BASH_REMATCH[5]}"
        
        # Fix the parsing issue - the password contains @ symbol
        # The actual password is "orteTeb23@4r" but it's being split incorrectly
        # Let's manually extract the correct parts
        if [[ "$DB_HOST" == "4r@34.44.134.77" ]]; then
            DB_PASS="orteTeb23@4r"
            DB_HOST="34.44.134.77"
        fi
        
        echo "  Connection details:"
        echo "    Host: $DB_HOST"
        echo "    Port: $DB_PORT"
        echo "    Database: $DB_NAME"
        echo "    User: $DB_USER"
        echo ""
        
        # Test connection with timeout
        if timeout 10 psql "postgresql://$DB_USER:$DB_PASS@$DB_HOST:$DB_PORT/$DB_NAME" -c "SELECT version();" >/dev/null 2>&1; then
            echo -e "${GREEN}✅ PostgreSQL connection successful!${NC}"
            
            # Test specific database operations
            echo -e "${YELLOW}  Testing database operations...${NC}"
            
            # Test basic query
            if timeout 10 psql "postgresql://$DB_USER:$DB_PASS@$DB_HOST:$DB_PORT/$DB_NAME" -c "SELECT 1 as test;" >/dev/null 2>&1; then
                echo -e "${GREEN}  ✅ Basic query test passed${NC}"
            else
                echo -e "${RED}  ❌ Basic query test failed${NC}"
            fi
            
            # Test table existence (if tables exist)
            if timeout 10 psql "postgresql://$DB_USER:$DB_PASS@$DB_HOST:$DB_PORT/$DB_NAME" -c "\dt" >/dev/null 2>&1; then
                echo -e "${GREEN}  ✅ Table listing test passed${NC}"
            else
                echo -e "${YELLOW}  ⚠️  Table listing test failed (may be normal if no tables exist)${NC}"
            fi
            
        else
            echo -e "${RED}❌ PostgreSQL connection failed!${NC}"
            echo -e "${YELLOW}  Troubleshooting steps:${NC}"
            echo "    1. Check if the database server is running"
            echo "    2. Verify the connection string format"
            echo "    3. Check firewall settings"
            echo "    4. Verify database credentials"
            echo "    5. Check if the database exists"
        fi
    else
        echo -e "${RED}❌ Could not parse database URL${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  psql client not found, trying alternative methods...${NC}"
    
    # Try using telnet to test port connectivity
    if command_exists telnet; then
        echo "  Testing port connectivity with telnet..."
        if timeout 5 telnet 34.44.134.77 5432 </dev/null 2>&1 | grep -q "Connected"; then
            echo -e "${GREEN}  ✅ Port 5432 is reachable${NC}"
        else
            echo -e "${RED}  ❌ Port 5432 is not reachable${NC}"
        fi
    fi
    
    # Try using nc (netcat) to test port connectivity
    if command_exists nc; then
        echo "  Testing port connectivity with netcat..."
        if timeout 5 nc -z 34.44.134.77 5432; then
            echo -e "${GREEN}  ✅ Port 5432 is reachable${NC}"
        else
            echo -e "${RED}  ❌ Port 5432 is not reachable${NC}"
        fi
    fi
fi

echo ""

# Test Redis connection
echo -e "${YELLOW}🔴 Testing Redis Connection...${NC}"

if command_exists redis-cli; then
    echo "  Using redis-cli client..."
    
    # Extract Redis connection details
    if [[ $REDIS_URL =~ redis://([^:]+):([^/]+) ]]; then
        REDIS_HOST="${BASH_REMATCH[1]}"
        REDIS_PORT="${BASH_REMATCH[2]}"
        
        echo "  Connection details:"
        echo "    Host: $REDIS_HOST"
        echo "    Port: $REDIS_PORT"
        echo ""
        
        # Test connection with timeout
        if timeout 10 redis-cli -h $REDIS_HOST -p $REDIS_PORT ping >/dev/null 2>&1; then
            echo -e "${GREEN}✅ Redis connection successful!${NC}"
            
            # Test basic Redis operations
            echo -e "${YELLOW}  Testing Redis operations...${NC}"
            
            # Test ping
            if timeout 10 redis-cli -h $REDIS_HOST -p $REDIS_PORT ping | grep -q "PONG"; then
                echo -e "${GREEN}  ✅ Ping test passed${NC}"
            else
                echo -e "${RED}  ❌ Ping test failed${NC}"
            fi
            
            # Test set/get
            if timeout 10 redis-cli -h $REDIS_HOST -p $REDIS_PORT set test_key "test_value" >/dev/null 2>&1 && \
               timeout 10 redis-cli -h $REDIS_HOST -p $REDIS_PORT get test_key | grep -q "test_value"; then
                echo -e "${GREEN}  ✅ Set/Get test passed${NC}"
                # Clean up
                timeout 10 redis-cli -h $REDIS_HOST -p $REDIS_PORT del test_key >/dev/null 2>&1
            else
                echo -e "${RED}  ❌ Set/Get test failed${NC}"
            fi
            
        else
            echo -e "${RED}❌ Redis connection failed!${NC}"
            echo -e "${YELLOW}  Troubleshooting steps:${NC}"
            echo "    1. Check if Redis server is running"
            echo "    2. Verify the connection string format"
            echo "    3. Check firewall settings"
            echo "    4. Verify Redis configuration"
        fi
    else
        echo -e "${RED}❌ Could not parse Redis URL${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  redis-cli client not found, trying alternative methods...${NC}"
    
    # Try using telnet to test port connectivity
    if command_exists telnet; then
        echo "  Testing port connectivity with telnet..."
        if timeout 5 telnet 10.8.45.99 6379 </dev/null 2>&1 | grep -q "Connected"; then
            echo -e "${GREEN}  ✅ Port 6379 is reachable${NC}"
        else
            echo -e "${RED}  ❌ Port 6379 is not reachable${NC}"
        fi
    fi
    
    # Try using nc (netcat) to test port connectivity
    if command_exists nc; then
        echo "  Testing port connectivity with netcat..."
        if timeout 5 nc -z 10.8.45.99 6379; then
            echo -e "${GREEN}  ✅ Port 6379 is reachable${NC}"
        else
            echo -e "${RED}  ❌ Port 6379 is not reachable${NC}"
        fi
    fi
fi

echo ""

# Test network connectivity
echo -e "${YELLOW}🌐 Testing Network Connectivity...${NC}"

# Test basic network connectivity
if ping -c 1 34.44.134.77 >/dev/null 2>&1; then
    echo -e "${GREEN}✅ PostgreSQL host (34.44.134.77) is reachable${NC}"
else
    echo -e "${RED}❌ PostgreSQL host (34.44.134.77) is not reachable${NC}"
fi

if ping -c 1 10.8.45.99 >/dev/null 2>&1; then
    echo -e "${GREEN}✅ Redis host (10.8.45.99) is reachable${NC}"
else
    echo -e "${RED}❌ Redis host (10.8.45.99) is not reachable${NC}"
fi

echo ""

# Test with Rust application
echo -e "${YELLOW}🦀 Testing with Rust Application...${NC}"

if command_exists cargo; then
    echo "  Testing configuration loading..."
    
    # Set environment variables
    export RUN_MODE="production"
    export DATABASE_URL="$DATABASE_URL"
    export REDIS_URL="$REDIS_URL"
    export JWT_SECRET="0ca368b9adc2aad05d3834f5aead1a647a3646cb34b7e05050890d0dc1b7da37"
    export AUTH_SERVICE_URL="https://orbitex-auth-service-976099405307.us-central1.run.app"
    
    # Test configuration loading
    if timeout 30 cargo run --bin test_config >/dev/null 2>&1; then
        echo -e "${GREEN}✅ Configuration loading test passed${NC}"
    else
        echo -e "${RED}❌ Configuration loading test failed${NC}"
        echo "  Run 'cargo run --bin test_config' for detailed error information"
    fi
else
    echo -e "${YELLOW}⚠️  Cargo not found, skipping Rust application test${NC}"
fi

echo ""
echo -e "${BLUE}🎯 Database Connection Test Complete${NC}"
echo ""
echo -e "${YELLOW}📋 Next Steps:${NC}"
echo "1. If PostgreSQL connection failed:"
echo "   - Check Google Cloud SQL instance status"
echo "   - Verify firewall rules allow connections from your IP"
echo "   - Check database credentials and permissions"
echo ""
echo "2. If Redis connection failed:"
echo "   - Check Google Cloud Memorystore instance status"
echo "   - Verify firewall rules allow connections from your IP"
echo "   - Check Redis configuration"
echo ""
echo "3. If both connections work:"
echo "   - The issue might be in the application code"
echo "   - Check the application logs for specific error messages"
