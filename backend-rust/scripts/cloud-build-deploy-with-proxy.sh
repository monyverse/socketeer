#!/bin/bash

# Google Cloud Build Deployment Script for Orbitex Backend with Cloud SQL Proxy
# This script uses Cloud Build and Cloud SQL Proxy for secure database connections

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
SERVICE_NAME="orbitex-backend"
IMAGE_NAME="gcr.io/$PROJECT_ID/$SERVICE_NAME"
VERSION=$(date +%Y%m%d-%H%M%S)
INSTANCE_NAME="orbitex-auth-db"
CONNECTION_NAME="$PROJECT_ID:$REGION:$INSTANCE_NAME"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🚀 Starting Google Cloud Build Deployment with Cloud SQL Proxy\033[0m"
echo -e "${BLUE}========================================================\033[0m"

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check prerequisites
echo -e "${YELLOW}📋 Checking prerequisites...\033[0m"

if ! command_exists gcloud; then
    echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed.\033[0m"
    echo "Please install it from: https://cloud.google.com/sdk/docs/install"
    exit 1
fi

echo -e "${GREEN}✅ Prerequisites check passed\033[0m"

# Authenticate with Google Cloud
echo -e "${YELLOW}🔐 Authenticating with Google Cloud...\033[0m"
gcloud auth login --no-launch-browser

# Set project
echo -e "${YELLOW}🏗️  Setting Google Cloud project...\033[0m"
gcloud config set project $PROJECT_ID

# Set region for Cloud Run
echo -e "${YELLOW}🌍 Setting Cloud Run region...\033[0m"
gcloud config set run/region $REGION

# Enable required APIs
echo -e "${YELLOW}🔧 Enabling required Google Cloud APIs...\033[0m"
gcloud services enable cloudbuild.googleapis.com
gcloud services enable run.googleapis.com
gcloud services enable containerregistry.googleapis.com
gcloud services enable sqladmin.googleapis.com
gcloud services enable redis.googleapis.com

# Build and push using Cloud Build
echo -e "${YELLOW}🔨 Building and pushing with Cloud Build...\033[0m"
gcloud builds submit --tag $IMAGE_NAME:$VERSION .

# Tag as latest
echo -e "${YELLOW}🏷️  Tagging as latest...\033[0m"
gcloud container images add-tag $IMAGE_NAME:$VERSION $IMAGE_NAME:latest --quiet

# Deploy to Cloud Run with Cloud SQL Proxy
echo -e "${YELLOW}🚀 Deploying to Google Cloud Run with Cloud SQL Proxy...\033[0m"
echo -e "${BLUE}📊 Deployment Configuration:\033[0m"
echo "  Service Name: $SERVICE_NAME"
echo "  Image: $IMAGE_NAME:$VERSION"
echo "  Region: $REGION"
echo "  Project: $PROJECT_ID"
echo "  Cloud SQL Connection: $CONNECTION_NAME"

gcloud run deploy "$SERVICE_NAME" \
    --image "$IMAGE_NAME:$VERSION" \
    --platform managed \
    --region "$REGION" \
    --allow-unauthenticated \
    --memory 2Gi \
    --cpu 2 \
    --max-instances 10 \
    --min-instances 1 \
    --add-cloudsql-instances "$CONNECTION_NAME" \
    --set-env-vars "DATABASE_URL=postgresql://postgres:orteTCF23r@localhost:5432/orbitex_auth_db" \
    --set-env-vars "REDIS_URL=redis://10.8.45.99:6379" \
    --set-env-vars "JWT_SECRET=0ca368b9adc2aad05d3834f5aead1a647a3646cb34b7e05050890d0dc1b7da37" \
    --set-env-vars "AUTH_SERVICE_URL=https://orbitex-auth-service-976099405307.us-central1.run.app"

# Get the service URL
SERVICE_URL=$(gcloud run services describe $SERVICE_NAME --region=$REGION --format='value(status.url)')

echo -e "${GREEN}✅ Deployment completed successfully!\033[0m"
echo -e "${GREEN}🌐 Service URL: $SERVICE_URL\033[0m"
echo -e "${GREEN}📊 View logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION\033[0m"

# Test the deployment
echo -e "${YELLOW}🧪 Testing deployment...\033[0m"
sleep 10

if curl -f -s "$SERVICE_URL/health" > /dev/null; then
    echo -e "${GREEN}✅ Health check passed!\033[0m"
else
    echo -e "${RED}❌ Health check failed!\033[0m"
    echo "Check the logs: gcloud logs tail --service=$SERVICE_NAME --region=$REGION"
fi

echo -e "${BLUE}🎉 Google Cloud Build deployment with Cloud SQL Proxy completed!\033[0m"
echo -e "${BLUE}Service is available at: $SERVICE_URL\033[0m"
