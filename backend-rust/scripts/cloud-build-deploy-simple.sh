#!/bin/bash

# Simple Google Cloud Build Deployment Script for Orbitex Backend
# Alternative approach with better error handling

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

echo -e "${BLUE}🚀 Starting Simple Google Cloud Build Deployment${NC}"
echo -e "${BLUE}===============================================${NC}"

# Check prerequisites
echo -e "${YELLOW}📋 Checking prerequisites...${NC}"

if ! command -v gcloud >/dev/null 2>&1; then
    echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed.${NC}"
    exit 1
fi

# Check authentication
if ! gcloud auth list --filter=status:ACTIVE --format="value(account)" | grep -q .; then
    echo -e "${YELLOW}⚠️  Not authenticated. Starting authentication flow...${NC}"
    gcloud auth login --no-launch-browser
fi

# Set project and region
echo -e "${YELLOW}🏗️  Setting up Google Cloud configuration...${NC}"
gcloud config set project $PROJECT_ID
gcloud config set run/region $REGION

# Enable required APIs
echo -e "${YELLOW}🔧 Enabling required APIs...${NC}"
gcloud services enable cloudbuild.googleapis.com --quiet
gcloud services enable run.googleapis.com --quiet
gcloud services enable containerregistry.googleapis.com --quiet

# Validate files
if [ ! -f "Cargo.toml" ] || [ ! -f "Dockerfile" ]; then
    echo -e "${RED}❌ Required files not found. Please run from backend-rust directory.${NC}"
    exit 1
fi

echo -e "${GREEN}✅ Prerequisites check passed${NC}"

# Build and deploy in steps
echo -e "${YELLOW}🔨 Step 1: Building Docker image...${NC}"
echo "This may take several minutes..."

# Use a simpler build approach (without timeout on macOS)
echo -e "${YELLOW}📋 Starting build process...${NC}"
if ! gcloud builds submit --tag $IMAGE_NAME:$VERSION . --quiet; then
    echo -e "${RED}❌ Build failed.${NC}"
    echo -e "${YELLOW}📋 Trying alternative build method...${NC}"
    
    # Alternative: build with different machine type
    if ! gcloud builds submit --tag $IMAGE_NAME:$VERSION . --machine-type=e2-highcpu-8 --quiet; then
        echo -e "${RED}❌ All build attempts failed.${NC}"
        echo -e "${YELLOW}📋 Troubleshooting:${NC}"
        echo "1. Check project permissions"
        echo "2. Verify billing is enabled"
        echo "3. Check Cloud Build quota"
        exit 1
    fi
fi

echo -e "${GREEN}✅ Build completed successfully${NC}"

# Tag as latest
echo -e "${YELLOW}🏷️  Tagging as latest...${NC}"
gcloud container images add-tag $IMAGE_NAME:$VERSION $IMAGE_NAME:latest --quiet

# Deploy to Cloud Run
echo -e "${YELLOW}🚀 Step 2: Deploying to Cloud Run...${NC}"

# Create environment variables file
cat > env.yaml << 'EOF'
RUN_MODE: "production"
DATABASE_URL: "postgresql://postgres:glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc@hopper.proxy.rlwy.net:47945/railway"
REDIS_URL: "redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565"
JWT_SECRET: "orbitex-auth-service-production-secret-key-2024"
AUTH_SERVICE_URL: "https://orbitex-auth-service-976099405307.us-central1.run.app"
RUST_LOG: "info"
RUST_BACKTRACE: "1"
EOF

# Deploy with environment variables from file
if ! gcloud run deploy $SERVICE_NAME \
    --image $IMAGE_NAME:$VERSION \
    --platform managed \
    --region $REGION \
    --allow-unauthenticated \
    --memory 8Gi \
    --cpu 2 \
    --max-instances 10 \
    --min-instances 1 \
    --timeout 3600 \
    --concurrency 80 \
    --env-vars-file env.yaml \
    --quiet; then
    
    echo -e "${RED}❌ Deployment failed.${NC}"
    echo -e "${YELLOW}📋 Checking service status...${NC}"
    gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.conditions[0].message)' || true
    rm -f env.yaml
    exit 1
fi

# Clean up
rm -f env.yaml

# Get service URL
SERVICE_URL=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)')

echo -e "${GREEN}✅ Deployment completed successfully!${NC}"
echo -e "${GREEN}🌐 Service URL: $SERVICE_URL${NC}"

# Health check
echo -e "${YELLOW}🧪 Testing deployment...${NC}"
sleep 10

for i in {1..5}; do
    echo -e "${YELLOW}Health check attempt $i/5...${NC}"
    if curl -f -s --max-time 30 "$SERVICE_URL/health" > /dev/null; then
        echo -e "${GREEN}✅ Health check passed!${NC}"
        break
    else
        if [ $i -eq 5 ]; then
            echo -e "${RED}❌ Health check failed after 5 attempts.${NC}"
            echo -e "${YELLOW}📋 Service may still be starting up.${NC}"
            echo -e "${YELLOW}📊 Check logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION${NC}"
        else
            echo -e "${YELLOW}⚠️  Health check failed, retrying in 10 seconds...${NC}"
            sleep 10
        fi
    fi
done

echo -e "${BLUE}🎉 Deployment completed!${NC}"
echo -e "${BLUE}Service URL: $SERVICE_URL${NC}"
echo -e "${BLUE}Logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION${NC}"
