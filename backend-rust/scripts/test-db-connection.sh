#!/bin/bash

# Test Database Connection Script
# This script tests the connection to your existing PostgreSQL database

set -e

# Configuration
DATABASE_HOST="34.44.134.77"
DATABASE_PORT="5432"
DATABASE_NAME="orbitex_auth_db"
DATABASE_USER="postgres"
DATABASE_PASSWORD="orteTeb23@4r"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🧪 Testing Database Connection${NC}"
echo -e "${BLUE}============================${NC}"

# Test network connectivity
echo -e "${YELLOW}🔍 Testing network connectivity...${NC}"
if nc -z $DATABASE_HOST $DATABASE_PORT 2>/dev/null; then
    echo -e "${GREEN}✅ Network connectivity successful${NC}"
else
    echo -e "${RED}❌ Network connectivity failed${NC}"
    echo "Host: $DATABASE_HOST"
    echo "Port: $DATABASE_PORT"
    exit 1
fi

# Test database connection
echo -e "${YELLOW}🔍 Testing database connection...${NC}"
if PGPASSWORD="$DATABASE_PASSWORD" psql -h $DATABASE_HOST -p $DATABASE_PORT -U $DATABASE_USER -d $DATABASE_NAME -c "SELECT version();" > /dev/null 2>&1; then
    echo -e "${GREEN}✅ Database connection successful!${NC}"
else
    echo -e "${RED}❌ Database connection failed!${NC}"
    echo "Please check:"
    echo "1. Database credentials are correct"
    echo "2. Database is running and accessible"
    echo "3. Firewall rules allow connections from your IP"
    exit 1
fi

echo -e "${BLUE}🎉 Database connection test completed!${NC}"
