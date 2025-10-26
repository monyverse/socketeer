#!/bin/bash

# Test Cloud SQL Connection Script
# This script tests the connection to Cloud SQL using the proxy

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
INSTANCE_NAME="orbitex-auth-db"
CONNECTION_NAME="$PROJECT_ID:$REGION:$INSTANCE_NAME"
DATABASE_NAME="orbitex_auth_db"
DATABASE_USER="postgres"
DATABASE_PASSWORD="orteTeb23@4r"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🧪 Testing Cloud SQL Connection\033[0m"
echo -e "${BLUE}============================\033[0m"

# Check if cloud-sql-proxy is installed
if ! command -v cloud-sql-proxy >/dev/null 2>&1; then
    echo -e "${YELLOW}📥 Installing Cloud SQL Proxy...\033[0m"
    
    # Download Cloud SQL Proxy
    curl -o cloud-sql-proxy https://storage.googleapis.com/cloud-sql-connectors/cloud-sql-proxy/v2.8.1/cloud-sql-proxy.linux.amd64
    chmod +x cloud-sql-proxy
    sudo mv cloud-sql-proxy /usr/local/bin/
    
    echo -e "${GREEN}✅ Cloud SQL Proxy installed\033[0m"
fi

# Start Cloud SQL Proxy in background
echo -e "${YELLOW}🔌 Starting Cloud SQL Proxy...\033[0m"
cloud-sql-proxy --instances=$CONNECTION_NAME --credentials-file=cloud-sql-proxy-key.json &
PROXY_PID=$!

# Wait for proxy to start
sleep 5

# Test connection
echo -e "${YELLOW}🔍 Testing database connection...\033[0m"
if PGPASSWORD="$DATABASE_PASSWORD" psql -h localhost -p 5432 -U $DATABASE_USER -d $DATABASE_NAME -c "SELECT version();" > /dev/null 2>&1; then
    echo -e "${GREEN}✅ Database connection successful!\033[0m"
else
    echo -e "${RED}❌ Database connection failed!\033[0m"
fi

# Stop proxy
kill $PROXY_PID 2>/dev/null || true

echo -e "${BLUE}🎉 Cloud SQL connection test completed!\033[0m"
