#!/bin/bash

# Simple Database Connection Test
# This script tests database connections without requiring Rust compilation

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔍 Simple Database Connection Test${NC}"
echo -e "${BLUE}================================${NC}"

# Configuration
DATABASE_URL="postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db"
REDIS_URL="redis://10.8.45.99:6379"

echo -e "${YELLOW}📊 Configuration:${NC}"
echo "  Database URL: $DATABASE_URL"
echo "  Redis URL: $REDIS_URL"
echo ""

# Test PostgreSQL connection with psql
echo -e "${YELLOW}🐘 Testing PostgreSQL Connection...${NC}"

if command -v psql >/dev/null 2>&1; then
    echo "  Using psql client..."
    
    # Test connection with proper URL encoding
    if psql "$DATABASE_URL" -c "SELECT version();" >/dev/null 2>&1; then
        echo -e "${GREEN}✅ PostgreSQL connection successful!${NC}"
        
        # Test basic operations
        echo -e "${YELLOW}  Testing database operations...${NC}"
        
        # Test basic query
        if psql "$DATABASE_URL" -c "SELECT 1 as test;" >/dev/null 2>&1; then
            echo -e "${GREEN}  ✅ Basic query test passed${NC}"
        else
            echo -e "${RED}  ❌ Basic query test failed${NC}"
        fi
        
        # Test database info
        echo -e "${YELLOW}  Database information:${NC}"
        psql "$DATABASE_URL" -c "SELECT current_database(), current_user, version();" 2>/dev/null || echo "  Could not retrieve database info"
        
    else
        echo -e "${RED}❌ PostgreSQL connection failed!${NC}"
        echo -e "${YELLOW}  Error details:${NC}"
        psql "$DATABASE_URL" -c "SELECT 1;" 2>&1 | head -5
    fi
else
    echo -e "${YELLOW}⚠️  psql client not found${NC}"
fi

echo ""

# Test Redis connection
echo -e "${YELLOW}🔴 Testing Redis Connection...${NC}"

if command -v redis-cli >/dev/null 2>&1; then
    echo "  Using redis-cli client..."
    
    # Extract Redis host and port
    if [[ $REDIS_URL =~ redis://([^:]+):([^/]+) ]]; then
        REDIS_HOST="${BASH_REMATCH[1]}"
        REDIS_PORT="${BASH_REMATCH[2]}"
        
        echo "  Connection details:"
        echo "    Host: $REDIS_HOST"
        echo "    Port: $REDIS_PORT"
        echo ""
        
        # Test connection
        if redis-cli -h $REDIS_HOST -p $REDIS_PORT ping >/dev/null 2>&1; then
            echo -e "${GREEN}✅ Redis connection successful!${NC}"
            
            # Test basic operations
            echo -e "${YELLOW}  Testing Redis operations...${NC}"
            
            # Test ping
            if redis-cli -h $REDIS_HOST -p $REDIS_PORT ping | grep -q "PONG"; then
                echo -e "${GREEN}  ✅ Ping test passed${NC}"
            else
                echo -e "${RED}  ❌ Ping test failed${NC}"
            fi
            
            # Test info
            echo -e "${YELLOW}  Redis information:${NC}"
            redis-cli -h $REDIS_HOST -p $REDIS_PORT info server 2>/dev/null | head -5 || echo "  Could not retrieve Redis info"
            
        else
            echo -e "${RED}❌ Redis connection failed!${NC}"
            echo -e "${YELLOW}  Error details:${NC}"
            redis-cli -h $REDIS_HOST -p $REDIS_PORT ping 2>&1 | head -3
        fi
    else
        echo -e "${RED}❌ Could not parse Redis URL${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  redis-cli client not found${NC}"
fi

echo ""

# Test network connectivity
echo -e "${YELLOW}🌐 Testing Network Connectivity...${NC}"

# Test PostgreSQL host
if ping -c 1 34.44.134.77 >/dev/null 2>&1; then
    echo -e "${GREEN}✅ PostgreSQL host (34.44.134.77) is reachable${NC}"
else
    echo -e "${RED}❌ PostgreSQL host (34.44.134.77) is not reachable${NC}"
fi

# Test Redis host
if ping -c 1 10.8.45.99 >/dev/null 2>&1; then
    echo -e "${GREEN}✅ Redis host (10.8.45.99) is reachable${NC}"
else
    echo -e "${RED}❌ Redis host (10.8.45.99) is not reachable${NC}"
fi

echo ""

# Test port connectivity
echo -e "${YELLOW}🔌 Testing Port Connectivity...${NC}"

# Test PostgreSQL port
if command -v nc >/dev/null 2>&1; then
    if nc -z 34.44.134.77 5432 2>/dev/null; then
        echo -e "${GREEN}✅ PostgreSQL port 5432 is open${NC}"
    else
        echo -e "${RED}❌ PostgreSQL port 5432 is closed${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  netcat not found, skipping port test${NC}"
fi

# Test Redis port
if command -v nc >/dev/null 2>&1; then
    if nc -z 10.8.45.99 6379 2>/dev/null; then
        echo -e "${GREEN}✅ Redis port 6379 is open${NC}"
    else
        echo -e "${RED}❌ Redis port 6379 is closed${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  netcat not found, skipping port test${NC}"
fi

echo ""
echo -e "${BLUE}🎯 Simple Database Connection Test Complete${NC}"
echo ""
echo -e "${YELLOW}📋 Summary:${NC}"
echo "1. PostgreSQL: Check if connection works with psql"
echo "2. Redis: Check if connection works with redis-cli"
echo "3. Network: Check if hosts are reachable"
echo "4. Ports: Check if required ports are open"
echo ""
echo -e "${YELLOW}🔧 Troubleshooting:${NC}"
echo "1. If PostgreSQL fails: Check Google Cloud SQL instance and firewall rules"
echo "2. If Redis fails: Check Google Cloud Memorystore instance and firewall rules"
echo "3. If network fails: Check your internet connection and VPN settings"
echo "4. If ports are closed: Check firewall rules and service status"
