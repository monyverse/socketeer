#!/bin/bash

# Google Cloud Deployment Script for Orbitex Backend
# This script deploys the Rust backend application to Google Cloud Platform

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

echo -e "${BLUE}🚀 Starting Google Cloud Deployment for Orbitex Backend${NC}"
echo -e "${BLUE}==================================================${NC}"

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check prerequisites
echo -e "${YELLOW}📋 Checking prerequisites...${NC}"

if ! command_exists gcloud; then
    echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed.${NC}"
    echo "Please install it from: https://cloud.google.com/sdk/docs/install"
    exit 1
fi

if ! command_exists docker; then
    echo -e "${RED}❌ Docker is not installed.${NC}"
    echo "Please install Docker from: https://docs.docker.com/get-docker/"
    exit 1
fi

echo -e "${GREEN}✅ Prerequisites check passed${NC}"

# Authenticate with Google Cloud
echo -e "${YELLOW}🔐 Authenticating with Google Cloud...${NC}"
gcloud auth login --no-launch-browser

# Set project
echo -e "${YELLOW}🏗️  Setting Google Cloud project...${NC}"
gcloud config set project $PROJECT_ID

# Enable required APIs
echo -e "${YELLOW}🔧 Enabling required Google Cloud APIs...${NC}"
gcloud services enable cloudbuild.googleapis.com
gcloud services enable run.googleapis.com
gcloud services enable containerregistry.googleapis.com
gcloud services enable sqladmin.googleapis.com
gcloud services enable redis.googleapis.com

# Configure Docker for Google Container Registry
echo -e "${YELLOW}🐳 Configuring Docker for Google Container Registry...${NC}"
gcloud auth configure-docker

# Build the Docker image
echo -e "${YELLOW}🔨 Building Docker image...${NC}"
docker build -t $IMAGE_NAME:$VERSION .
docker tag $IMAGE_NAME:$VERSION $IMAGE_NAME:latest

# Push the image to Google Container Registry
echo -e "${YELLOW}📤 Pushing image to Google Container Registry...${NC}"
docker push $IMAGE_NAME:$VERSION
docker push $IMAGE_NAME:latest

# Deploy to Cloud Run
echo -e "${YELLOW}🚀 Deploying to Google Cloud Run...${NC}"
gcloud run deploy $SERVICE_NAME \
    --image $IMAGE_NAME:$VERSION \
    --platform managed \
    --region $REGION \
    --allow-unauthenticated \
    --port 3000 \
    --memory 2Gi \
    --cpu 2 \
    --max-instances 10 \
    --min-instances 1 \
    --set-env-vars "RUN_MODE=production" \
    --set-env-vars "DATABASE_URL=postgresql://postgres:glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc@hopper.proxy.rlwy.net:47945/railway" \
    --set-env-vars "REDIS_URL=redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565" \
    --set-env-vars "JWT_SECRET=your-production-jwt-secret-change-this-in-production"

# Get the service URL
SERVICE_URL=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)')

echo -e "${GREEN}✅ Deployment completed successfully!${NC}"
echo -e "${GREEN}🌐 Service URL: $SERVICE_URL${NC}"
echo -e "${GREEN}📊 View logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION${NC}"

# Test the deployment
echo -e "${YELLOW}🧪 Testing deployment...${NC}"
sleep 10

if curl -f -s "$SERVICE_URL/health" > /dev/null; then
    echo -e "${GREEN}✅ Health check passed!${NC}"
else
    echo -e "${RED}❌ Health check failed!${NC}"
    echo "Check the logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION"
fi

echo -e "${BLUE}🎉 Google Cloud deployment completed!${NC}"
echo -e "${BLUE}Service is available at: $SERVICE_URL${NC}"
