#!/bin/bash

# Start Local Cloud SQL Proxy for Development
# This script starts Cloud SQL Proxy for local development

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
INSTANCE_NAME="orbitex-auth-db"
CONNECTION_NAME="$PROJECT_ID:$REGION:$INSTANCE_NAME"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔌 Starting Local Cloud SQL Proxy\033[0m"
echo -e "${BLUE}================================\033[0m"

# Check if cloud-sql-proxy is installed
if ! command -v cloud-sql-proxy >/dev/null 2>&1; then
    echo -e "${RED}❌ Cloud SQL Proxy is not installed.\033[0m"
    echo "Please run: ./setup-cloud-sql-proxy.sh"
    exit 1
fi

# Check if credentials file exists
if [ ! -f "cloud-sql-proxy-key.json" ]; then
    echo -e "${RED}❌ Cloud SQL Proxy credentials file not found.\033[0m"
    echo "Please run: ./setup-cloud-sql-proxy.sh"
    exit 1
fi

echo -e "${YELLOW}🔌 Starting Cloud SQL Proxy for local development...\033[0m"
echo -e "${BLUE}📊 Connection: $CONNECTION_NAME\033[0m"
echo -e "${BLUE}🌐 Local port: 5432\033[0m"
echo -e "${BLUE}🔑 Database URL: postgresql://postgres:orteTCF23r@localhost:5432/orbitex_auth_db\033[0m"
echo -e "${YELLOW}Press Ctrl+C to stop the proxy\033[0m"

# Start Cloud SQL Proxy
cloud-sql-proxy --instances=$CONNECTION_NAME --credentials-file=cloud-sql-proxy-key.json
