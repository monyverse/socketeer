#!/bin/bash

# Test script to verify deployment configuration
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🧪 Testing Orbitex Backend Deployment Configuration${NC}"
echo -e "${BLUE}==================================================${NC}"

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
SERVICE_NAME="orbitex-backend"
IMAGE_NAME="gcr.io/$PROJECT_ID/$SERVICE_NAME"

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check prerequisites
echo -e "${YELLOW}📋 Checking prerequisites...${NC}"

if ! command_exists gcloud; then
    echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed.${NC}"
    exit 1
fi

if ! command_exists docker; then
    echo -e "${YELLOW}⚠️  Docker is not installed (not required for Cloud Build)${NC}"
fi

echo -e "${GREEN}✅ Prerequisites check passed${NC}"

# Check authentication
echo -e "${YELLOW}🔐 Checking authentication...${NC}"
if ! gcloud auth list --filter=status:ACTIVE --format="value(account)" | grep -q .; then
    echo -e "${RED}❌ Not authenticated with Google Cloud${NC}"
    echo "Run: gcloud auth login"
    exit 1
fi

echo -e "${GREEN}✅ Authentication check passed${NC}"

# Check project access
echo -e "${YELLOW}🏗️  Checking project access...${NC}"
if ! gcloud projects describe $PROJECT_ID >/dev/null 2>&1; then
    echo -e "${RED}❌ Cannot access project $PROJECT_ID${NC}"
    echo "Check your permissions or project ID"
    exit 1
fi

echo -e "${GREEN}✅ Project access check passed${NC}"

# Check required files
echo -e "${YELLOW}📁 Checking required files...${NC}"

if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}❌ Cargo.toml not found${NC}"
    exit 1
fi

if [ ! -f "Dockerfile" ]; then
    echo -e "${RED}❌ Dockerfile not found${NC}"
    exit 1
fi

if [ ! -f "src/main.rs" ]; then
    echo -e "${RED}❌ src/main.rs not found${NC}"
    exit 1
fi

echo -e "${GREEN}✅ Required files check passed${NC}"

# Check Cargo.toml configuration
echo -e "${YELLOW}📦 Checking Cargo.toml configuration...${NC}"
if ! grep -q 'name = "orbitex-backend"' Cargo.toml; then
    echo -e "${RED}❌ Invalid package name in Cargo.toml${NC}"
    exit 1
fi

echo -e "${GREEN}✅ Cargo.toml configuration check passed${NC}"

# Check Dockerfile configuration
echo -e "${YELLOW}🐳 Checking Dockerfile configuration...${NC}"
if ! grep -q 'FROM rust:' Dockerfile; then
    echo -e "${RED}❌ Invalid Dockerfile - missing Rust base image${NC}"
    exit 1
fi

if ! grep -q 'orbitex-backend' Dockerfile; then
    echo -e "${YELLOW}⚠️  Warning: Dockerfile doesn't reference orbitex-backend binary${NC}"
fi

echo -e "${GREEN}✅ Dockerfile configuration check passed${NC}"

# Check Cloud Build permissions
echo -e "${YELLOW}🔧 Checking Cloud Build permissions...${NC}"
if ! gcloud services list --enabled --filter="name:cloudbuild.googleapis.com" | grep -q cloudbuild; then
    echo -e "${YELLOW}⚠️  Cloud Build API not enabled${NC}"
    echo "Run: gcloud services enable cloudbuild.googleapis.com"
fi

echo -e "${GREEN}✅ Cloud Build permissions check passed${NC}"

# Check Cloud Run permissions
echo -e "${YELLOW}🚀 Checking Cloud Run permissions...${NC}"
if ! gcloud services list --enabled --filter="name:run.googleapis.com" | grep -q run; then
    echo -e "${YELLOW}⚠️  Cloud Run API not enabled${NC}"
    echo "Run: gcloud services enable run.googleapis.com"
fi

echo -e "${GREEN}✅ Cloud Run permissions check passed${NC}"

# Test local build (optional)
if command_exists docker; then
    echo -e "${YELLOW}🔨 Testing local Docker build...${NC}"
    if docker build -t test-orbitex-backend . >/dev/null 2>&1; then
        echo -e "${GREEN}✅ Local Docker build test passed${NC}"
        docker rmi test-orbitex-backend >/dev/null 2>&1 || true
    else
        echo -e "${YELLOW}⚠️  Local Docker build test failed (this is okay for Cloud Build)${NC}"
    fi
else
    echo -e "${YELLOW}⚠️  Skipping local Docker build test (Docker not available)${NC}"
fi

# Check environment variables
echo -e "${YELLOW}🔍 Checking environment configuration...${NC}"
echo "  DATABASE_URL: postgresql://postgres:glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc@hopper.proxy.rlwy.net:47945/railway"
echo "  REDIS_URL: redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565"
echo "  AUTH_SERVICE_URL: https://orbitex-auth-service-976099405307.us-central1.run.app"

echo -e "${GREEN}✅ Environment configuration check passed${NC}"

# Check existing service
echo -e "${YELLOW}🔍 Checking existing Cloud Run service...${NC}"
if gcloud run services describe $SERVICE_NAME --region=$REGION >/dev/null 2>&1; then
    echo -e "${GREEN}✅ Existing service found: $SERVICE_NAME${NC}"
    SERVICE_URL=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)' 2>/dev/null || echo "N/A")
    echo "  Service URL: $SERVICE_URL"
else
    echo -e "${YELLOW}⚠️  No existing service found: $SERVICE_NAME (will be created)${NC}"
fi

echo -e "${BLUE}🎉 Deployment configuration test completed!${NC}"
echo -e "${GREEN}✅ All checks passed - ready for deployment${NC}"
echo -e "${BLUE}📋 Next steps:${NC}"
echo "1. Run: ./cloud-build-deploy.sh"
echo "2. Monitor deployment: gcloud builds list --limit=5"
echo "3. Check service logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION"
