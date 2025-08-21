#!/bin/bash

# Google Cloud Build Deployment Script for Orbitex Backend
# This script uses Cloud Build instead of local Docker to avoid disk space issues

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
SERVICE_NAME="orbitex-backend"
IMAGE_NAME="gcr.io/$PROJECT_ID/$SERVICE_NAME"
VERSION=$(date +%Y%m%d-%H%M%S)

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🚀 Starting Google Cloud Build Deployment for Orbitex Backend${NC}"
echo -e "${BLUE}========================================================${NC}"

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to check if user is authenticated
check_auth() {
    if ! gcloud auth list --filter=status:ACTIVE --format="value(account)" | grep -q .; then
        return 1
    fi
    return 0
}

# Check prerequisites
echo -e "${YELLOW}📋 Checking prerequisites...${NC}"

if ! command_exists gcloud; then
    echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed.${NC}"
    echo "Please install it from: https://cloud.google.com/sdk/docs/install"
    exit 1
fi

echo -e "${GREEN}✅ Prerequisites check passed${NC}"

# Check authentication
echo -e "${YELLOW}🔐 Checking authentication...${NC}"
if ! check_auth; then
    echo -e "${YELLOW}⚠️  Not authenticated. Starting authentication flow...${NC}"
    gcloud auth login --no-launch-browser
else
    echo -e "${GREEN}✅ Already authenticated${NC}"
fi

# Set project
echo -e "${YELLOW}🏗️  Setting Google Cloud project...${NC}"
gcloud config set project $PROJECT_ID

# Set region for Cloud Run
echo -e "${YELLOW}🌍 Setting Cloud Run region...${NC}"
gcloud config set run/region $REGION

# Enable required APIs
echo -e "${YELLOW}🔧 Enabling required Google Cloud APIs...${NC}"
gcloud services enable cloudbuild.googleapis.com
gcloud services enable run.googleapis.com
gcloud services enable containerregistry.googleapis.com
gcloud services enable sqladmin.googleapis.com
gcloud services enable redis.googleapis.com

# Validate configuration
echo -e "${YELLOW}🔍 Validating configuration...${NC}"
if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}❌ Cargo.toml not found. Please run this script from the backend-rust directory.${NC}"
    exit 1
fi

if [ ! -f "Dockerfile" ]; then
    echo -e "${RED}❌ Dockerfile not found. Please run this script from the backend-rust directory.${NC}"
    exit 1
fi

echo -e "${GREEN}✅ Configuration validation passed${NC}"

# Build and push using Cloud Build
echo -e "${YELLOW}🔨 Building and pushing with Cloud Build...${NC}"
gcloud builds submit --tag $IMAGE_NAME:$VERSION .

# Tag as latest
echo -e "${YELLOW}🏷️  Tagging as latest...${NC}"
gcloud container images add-tag $IMAGE_NAME:$VERSION $IMAGE_NAME:latest --quiet

# Deploy to Cloud Run
echo -e "${YELLOW}🚀 Deploying to Google Cloud Run...${NC}"
echo -e "${BLUE}📊 Deployment Configuration:${NC}"
echo "  Service Name: $SERVICE_NAME"
echo "  Image: $IMAGE_NAME:$VERSION"
echo "  Region: $REGION"
echo "  Project: $PROJECT_ID"

# Deploy with proper environment variables and configuration
gcloud run deploy "$SERVICE_NAME" \
    --image "$IMAGE_NAME:$VERSION" \
    --platform managed \
    --region "$REGION" \
    --allow-unauthenticated \
    --memory 8Gi \
    --cpu 2 \
    --max-instances 10 \
    --min-instances 1 \
    --timeout 3600 \
    --concurrency 80 \
    --set-env-vars "RUN_MODE=production" \
    --set-env-vars "DATABASE_URL=postgresql://postgres:glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc@hopper.proxy.rlwy.net:47945/railway" \
    --set-env-vars "REDIS_URL=redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565" \
    --set-env-vars "JWT_SECRET=orbitex-auth-service-production-secret-key-2025" \
    --set-env-vars "AUTH_SERVICE_URL=https://orbitex-auth-service-976099405307.us-central1.run.app" \
    --set-env-vars "RUST_LOG=info" \
    --set-env-vars "RUST_BACKTRACE=1" 

# Get the service URL
SERVICE_URL=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)')

echo -e "${GREEN}✅ Deployment completed successfully!${NC}"
echo -e "${GREEN}🌐 Service URL: $SERVICE_URL${NC}"
echo -e "${GREEN}📊 View logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION${NC}"

# Test the deployment with retries
echo -e "${YELLOW}🧪 Testing deployment...${NC}"
sleep 15

MAX_RETRIES=5
RETRY_COUNT=0
HEALTH_CHECK_PASSED=false

while [ $RETRY_COUNT -lt $MAX_RETRIES ] && [ "$HEALTH_CHECK_PASSED" = false ]; do
    echo -e "${YELLOW}Attempt $((RETRY_COUNT + 1)) of $MAX_RETRIES...${NC}"
    
    if curl -f -s --max-time 30 "$SERVICE_URL/health" > /dev/null; then
        echo -e "${GREEN}✅ Health check passed!${NC}"
        HEALTH_CHECK_PASSED=true
    else
        echo -e "${YELLOW}⚠️  Health check failed, retrying in 10 seconds...${NC}"
        RETRY_COUNT=$((RETRY_COUNT + 1))
        sleep 10
    fi
done

if [ "$HEALTH_CHECK_PASSED" = false ]; then
    echo -e "${RED}❌ Health check failed after $MAX_RETRIES attempts!${NC}"
    echo -e "${YELLOW}🔍 Checking service logs for issues...${NC}"
    gcloud logs tail --service=$SERVICE_NAME --region=$REGION --limit=50
    echo -e "${YELLOW}📋 Manual troubleshooting steps:${NC}"
    echo "1. Check the service logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION"
    echo "2. Verify environment variables are set correctly"
    echo "3. Check if the service is starting up properly"
    echo "4. Verify database and Redis connections"
    exit 1
fi

# Additional verification
echo -e "${YELLOW}🔍 Performing additional verification...${NC}"

# Check if the service is responding to basic requests
if curl -f -s --max-time 30 "$SERVICE_URL/" > /dev/null; then
    echo -e "${GREEN}✅ Root endpoint responding${NC}"
else
    echo -e "${YELLOW}⚠️  Root endpoint not responding (this might be expected)${NC}"
fi

# Check service status
SERVICE_STATUS=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.conditions[0].status)')
if [ "$SERVICE_STATUS" = "True" ]; then
    echo -e "${GREEN}✅ Service is ready${NC}"
else
    echo -e "${RED}❌ Service is not ready${NC}"
    gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.conditions[0].message)'
fi

echo -e "${BLUE}🎉 Google Cloud Build deployment completed!${NC}"
echo -e "${BLUE}Service is available at: $SERVICE_URL${NC}"
echo -e "${BLUE}📊 Monitor logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION${NC}"
echo -e "${BLUE}🔧 Update service: ./cloud-build-deploy.sh${NC}"
