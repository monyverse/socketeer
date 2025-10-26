#!/bin/bash

# Test script for Cloud Run deployment environment verification
# This script tests the environment variables and database connections

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔍 Cloud Run Deployment Environment Verification${NC}"
echo -e "${BLUE}===============================================${NC}"

# Configuration from deployment script
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
SERVICE_NAME="orbitex-backend"

# Environment variables that should be set
EXPECTED_ENV_VARS=(
    "RUN_MODE"
    "DATABASE_URL"
    "REDIS_URL"
    "JWT_SECRET"
    "AUTH_SERVICE_URL"
)

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to test PostgreSQL connection
test_postgres_connection() {
    echo -e "${YELLOW}🔍 Testing PostgreSQL connection...${NC}"
    
    local db_url="$1"
    if [[ -z "$db_url" ]]; then
        echo -e "${RED}❌ DATABASE_URL is not set${NC}"
        return 1
    fi
    
    # Extract connection details from URL
    if [[ "$db_url" =~ postgresql://([^:]+):([^@]+)@([^:]+):([^/]+)/(.+) ]]; then
        local username="${BASH_REMATCH[1]}"
        local password="${BASH_REMATCH[2]}"
        local host="${BASH_REMATCH[3]}"
        local port="${BASH_REMATCH[4]}"
        local database="${BASH_REMATCH[5]}"
        
        echo -e "${BLUE}📊 PostgreSQL Connection Details:${NC}"
        echo "  Host: $host"
        echo "  Port: $port"
        echo "  Database: $database"
        echo "  Username: $username"
        echo "  Password: [HIDDEN]"
        
        # Test connection using psql if available
        if command_exists psql; then
            echo -e "${YELLOW}🔍 Testing with psql...${NC}"
            if PGPASSWORD="$password" psql -h "$host" -p "$port" -U "$username" -d "$database" -c "SELECT 1 as test;" 2>/dev/null; then
                echo -e "${GREEN}✅ PostgreSQL connection successful with psql${NC}"
            else
                echo -e "${RED}❌ PostgreSQL connection failed with psql${NC}"
                return 1
            fi
        else
            echo -e "${YELLOW}⚠️  psql not available, skipping direct connection test${NC}"
        fi
        
        # Test connection using curl to the service
        echo -e "${YELLOW}🔍 Testing database health via API...${NC}"
        local service_url=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)' 2>/dev/null || echo "")
        
        if [[ -n "$service_url" ]]; then
            echo "Service URL: $service_url"
            if curl -f -s "$service_url/health/db" > /dev/null; then
                echo -e "${GREEN}✅ Database health check passed via API${NC}"
            else
                echo -e "${RED}❌ Database health check failed via API${NC}"
                return 1
            fi
        else
            echo -e "${YELLOW}⚠️  Could not get service URL, skipping API test${NC}"
        fi
        
    else
        echo -e "${RED}❌ Invalid DATABASE_URL format${NC}"
        return 1
    fi
}

# Function to test Redis connection
test_redis_connection() {
    echo -e "${YELLOW}🔍 Testing Redis connection...${NC}"
    
    local redis_url="$1"
    if [[ -z "$redis_url" ]]; then
        echo -e "${RED}❌ REDIS_URL is not set${NC}"
        return 1
    fi
    
    # Extract connection details from URL
    if [[ "$redis_url" =~ redis://([^:]+):([^/]+) ]]; then
        local host="${BASH_REMATCH[1]}"
        local port="${BASH_REMATCH[2]}"
        
        echo -e "${BLUE}📊 Redis Connection Details:${NC}"
        echo "  Host: $host"
        echo "  Port: $port"
        
        # Test connection using redis-cli if available
        if command_exists redis-cli; then
            echo -e "${YELLOW}🔍 Testing with redis-cli...${NC}"
            if redis-cli -h "$host" -p "$port" ping 2>/dev/null | grep -q "PONG"; then
                echo -e "${GREEN}✅ Redis connection successful with redis-cli${NC}"
            else
                echo -e "${RED}❌ Redis connection failed with redis-cli${NC}"
                return 1
            fi
        else
            echo -e "${YELLOW}⚠️  redis-cli not available, skipping direct connection test${NC}"
        fi
        
        # Test connection using telnet
        if command_exists telnet; then
            echo -e "${YELLOW}🔍 Testing with telnet...${NC}"
            if timeout 5 bash -c "</dev/tcp/$host/$port" 2>/dev/null; then
                echo -e "${GREEN}✅ Redis port is reachable via telnet${NC}"
            else
                echo -e "${RED}❌ Redis port is not reachable via telnet${NC}"
                return 1
            fi
        else
            echo -e "${YELLOW}⚠️  telnet not available, skipping port test${NC}"
        fi
        
    else
        echo -e "${RED}❌ Invalid REDIS_URL format${NC}"
        return 1
    fi
}

# Function to check environment variables
check_environment_variables() {
    echo -e "${YELLOW}🔍 Checking environment variables...${NC}"
    
    local missing_vars=()
    
    for var in "${EXPECTED_ENV_VARS[@]}"; do
        if [[ -z "${!var}" ]]; then
            missing_vars+=("$var")
        else
            echo -e "${GREEN}✅ $var is set${NC}"
            if [[ "$var" == "JWT_SECRET" ]]; then
                echo "  Value: [HIDDEN] (${#JWT_SECRET} characters)"
            else
                echo "  Value: ${!var}"
            fi
        fi
    done
    
    if [[ ${#missing_vars[@]} -gt 0 ]]; then
        echo -e "${RED}❌ Missing environment variables:${NC}"
        for var in "${missing_vars[@]}"; do
            echo "  - $var"
        done
        return 1
    fi
    
    echo -e "${GREEN}✅ All required environment variables are set${NC}"
}

# Function to check Google Cloud configuration
check_gcloud_config() {
    echo -e "${YELLOW}🔍 Checking Google Cloud configuration...${NC}"
    
    if ! command_exists gcloud; then
        echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed${NC}"
        return 1
    fi
    
    # Check if authenticated
    if ! gcloud auth list --filter=status:ACTIVE --format="value(account)" | grep -q .; then
        echo -e "${RED}❌ Not authenticated with Google Cloud${NC}"
        return 1
    fi
    
    # Check current project
    local current_project=$(gcloud config get-value project 2>/dev/null)
    if [[ "$current_project" != "$PROJECT_ID" ]]; then
        echo -e "${YELLOW}⚠️  Current project ($current_project) doesn't match expected ($PROJECT_ID)${NC}"
        echo -e "${YELLOW}   Run: gcloud config set project $PROJECT_ID${NC}"
    else
        echo -e "${GREEN}✅ Current project matches expected: $PROJECT_ID${NC}"
    fi
    
    # Check if service exists
    if gcloud run services describe $SERVICE_NAME --region=$REGION >/dev/null 2>&1; then
        echo -e "${GREEN}✅ Cloud Run service exists: $SERVICE_NAME${NC}"
        
        # Get service details
        local service_url=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)')
        echo "  URL: $service_url"
        
        # Test service health
        if curl -f -s "$service_url/health" > /dev/null; then
            echo -e "${GREEN}✅ Service health check passed${NC}"
        else
            echo -e "${RED}❌ Service health check failed${NC}"
        fi
    else
        echo -e "${RED}❌ Cloud Run service does not exist: $SERVICE_NAME${NC}"
        return 1
    fi
}

# Function to test network connectivity
test_network_connectivity() {
    echo -e "${YELLOW}🔍 Testing network connectivity...${NC}"
    
    # Test PostgreSQL host connectivity
    local pg_host="34.44.134.77"
    local pg_port="5432"
    
    if timeout 5 bash -c "</dev/tcp/$pg_host/$pg_port" 2>/dev/null; then
        echo -e "${GREEN}✅ PostgreSQL host is reachable: $pg_host:$pg_port${NC}"
    else
        echo -e "${RED}❌ PostgreSQL host is not reachable: $pg_host:$pg_port${NC}"
        return 1
    fi
    
    # Test Redis host connectivity
    local redis_host="10.8.45.99"
    local redis_port="6379"
    
    if timeout 5 bash -c "</dev/tcp/$redis_host/$redis_port" 2>/dev/null; then
        echo -e "${GREEN}✅ Redis host is reachable: $redis_host:$redis_port${NC}"
    else
        echo -e "${RED}❌ Redis host is not reachable: $redis_host:$redis_port${NC}"
        return 1
    fi
}

# Main execution
main() {
    echo -e "${BLUE}🚀 Starting comprehensive environment verification...${NC}"
    
    # Check prerequisites
    echo -e "${YELLOW}📋 Checking prerequisites...${NC}"
    if ! command_exists gcloud; then
        echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed${NC}"
        exit 1
    fi
    
    if ! command_exists curl; then
        echo -e "${RED}❌ curl is not installed${NC}"
        exit 1
    fi
    
    echo -e "${GREEN}✅ Prerequisites check passed${NC}"
    
    # Set environment variables from deployment script
    export RUN_MODE="production"
    export DATABASE_URL="postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db"
    export REDIS_URL="redis://10.8.45.99:6379"
    export JWT_SECRET="0ca368b9adc2aad05d3834f5aead1a647a3646cb34b7e05050890d0dc1b7da37"
    export AUTH_SERVICE_URL="https://orbitex-auth-service-976099405307.us-central1.run.app"
    
    echo -e "${BLUE}📝 Environment variables set for testing${NC}"
    
    # Run all tests
    local all_tests_passed=true
    
    echo -e "${BLUE}===============================================${NC}"
    
    if ! check_environment_variables; then
        all_tests_passed=false
    fi
    
    echo -e "${BLUE}===============================================${NC}"
    
    if ! check_gcloud_config; then
        all_tests_passed=false
    fi
    
    echo -e "${BLUE}===============================================${NC}"
    
    if ! test_network_connectivity; then
        all_tests_passed=false
    fi
    
    echo -e "${BLUE}===============================================${NC}"
    
    if ! test_postgres_connection "$DATABASE_URL"; then
        all_tests_passed=false
    fi
    
    echo -e "${BLUE}===============================================${NC}"
    
    if ! test_redis_connection "$REDIS_URL"; then
        all_tests_passed=false
    fi
    
    echo -e "${BLUE}===============================================${NC}"
    
    # Summary
    if [[ "$all_tests_passed" == true ]]; then
        echo -e "${GREEN}🎉 All tests passed! Environment is properly configured.${NC}"
        echo -e "${GREEN}✅ Cloud Run deployment should work correctly.${NC}"
        exit 0
    else
        echo -e "${RED}❌ Some tests failed. Please fix the issues before deploying.${NC}"
        exit 1
    fi
}

# Run main function
main "$@"
