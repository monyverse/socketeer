#!/bin/bash

# Test script for Orbitex Backend deployment
# This script tests the deployed service to ensure it's working correctly

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
SERVICE_NAME="orbitex-backend"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🧪 Testing Orbitex Backend Deployment${NC}"
echo -e "${BLUE}=====================================${NC}"

# Get the service URL
echo -e "${YELLOW}📡 Getting service URL...${NC}"
SERVICE_URL=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)')

if [ -z "$SERVICE_URL" ]; then
    echo -e "${RED}❌ Could not get service URL. Is the service deployed?${NC}"
    exit 1
fi

echo -e "${GREEN}✅ Service URL: $SERVICE_URL${NC}"

# Test health endpoint
echo -e "${YELLOW}🏥 Testing health endpoint...${NC}"
HEALTH_RESPONSE=$(curl -s -w "%{http_code}" "$SERVICE_URL/health" -o /tmp/health_response)

if [ "$HEALTH_RESPONSE" = "200" ]; then
    echo -e "${GREEN}✅ Health check passed (HTTP 200)${NC}"
    echo "Response: $(cat /tmp/health_response)"
else
    echo -e "${RED}❌ Health check failed (HTTP $HEALTH_RESPONSE)${NC}"
    echo "Response: $(cat /tmp/health_response)"
fi

# Test database health endpoint
echo -e "${YELLOW}🗄️  Testing database health endpoint...${NC}"
DB_HEALTH_RESPONSE=$(curl -s -w "%{http_code}" "$SERVICE_URL/health/db" -o /tmp/db_health_response)

if [ "$DB_HEALTH_RESPONSE" = "200" ]; then
    echo -e "${GREEN}✅ Database health check passed (HTTP 200)${NC}"
    echo "Response: $(cat /tmp/db_health_response)"
else
    echo -e "${YELLOW}⚠️  Database health check failed (HTTP $DB_HEALTH_RESPONSE)${NC}"
    echo "Response: $(cat /tmp/db_health_response)"
fi

# Test root endpoint
echo -e "${YELLOW}🏠 Testing root endpoint...${NC}"
ROOT_RESPONSE=$(curl -s -w "%{http_code}" "$SERVICE_URL/" -o /tmp/root_response)

if [ "$ROOT_RESPONSE" = "200" ] || [ "$ROOT_RESPONSE" = "404" ]; then
    echo -e "${GREEN}✅ Root endpoint responding (HTTP $ROOT_RESPONSE)${NC}"
    echo "Response: $(cat /tmp/root_response)"
else
    echo -e "${YELLOW}⚠️  Root endpoint not responding as expected (HTTP $ROOT_RESPONSE)${NC}"
    echo "Response: $(cat /tmp/root_response)"
fi

# Test markets endpoint (if available)
echo -e "${YELLOW}📊 Testing markets endpoint...${NC}"
MARKETS_RESPONSE=$(curl -s -w "%{http_code}" "$SERVICE_URL/api/v2/markets" -o /tmp/markets_response)

if [ "$MARKETS_RESPONSE" = "200" ]; then
    echo -e "${GREEN}✅ Markets endpoint working (HTTP 200)${NC}"
    echo "Response: $(cat /tmp/markets_response | head -c 200)..."
elif [ "$MARKETS_RESPONSE" = "401" ]; then
    echo -e "${YELLOW}⚠️  Markets endpoint requires authentication (HTTP 401)${NC}"
else
    echo -e "${YELLOW}⚠️  Markets endpoint not responding as expected (HTTP $MARKETS_RESPONSE)${NC}"
    echo "Response: $(cat /tmp/markets_response)"
fi

# Check service status
echo -e "${YELLOW}📈 Checking service status...${NC}"
SERVICE_STATUS=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.conditions[0].status)')
SERVICE_MESSAGE=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.conditions[0].message)')

if [ "$SERVICE_STATUS" = "True" ]; then
    echo -e "${GREEN}✅ Service is ready${NC}"
    echo "Status: $SERVICE_MESSAGE"
else
    echo -e "${RED}❌ Service is not ready${NC}"
    echo "Status: $SERVICE_MESSAGE"
fi

# Check recent logs
echo -e "${YELLOW}📋 Checking recent logs...${NC}"
echo "Recent logs (last 10 lines):"
gcloud logs tail --service=$SERVICE_NAME --region=$REGION --limit=10 --format="value(timestamp,severity,textPayload)" | head -10

# Cleanup
rm -f /tmp/health_response /tmp/db_health_response /tmp/root_response /tmp/markets_response

echo -e "${BLUE}🎉 Deployment testing completed!${NC}"
echo -e "${BLUE}Service URL: $SERVICE_URL${NC}"
echo -e "${BLUE}Monitor logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION${NC}"
