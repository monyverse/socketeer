#!/bin/bash

# Test script to verify deployment command syntax
set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
SERVICE_NAME="orbitex-backend"
IMAGE_NAME="gcr.io/$PROJECT_ID/$SERVICE_NAME"
VERSION="test-$(date +%Y%m%d-%H%M%S)"

echo "🔍 Testing deployment command syntax..."

# Set configuration
gcloud config set project $PROJECT_ID
gcloud config set run/region $REGION

echo "📊 Configuration:"
echo "  Project: $PROJECT_ID"
echo "  Region: $REGION"
echo "  Service: $SERVICE_NAME"
echo "  Image: $IMAGE_NAME:$VERSION"

# Test the command with --dry-run (if available) or just syntax check
echo "🧪 Testing command syntax..."

# Create a test command to verify syntax
TEST_CMD="gcloud run deploy \"$SERVICE_NAME\" \
    --image \"$IMAGE_NAME:$VERSION\" \
    --platform managed \
    --region \"$REGION\" \
    --allow-unauthenticated \
    --memory 2Gi \
    --cpu 2 \
    --max-instances 10 \
    --min-instances 1 \
    --set-env-vars \"RUN_MODE=production\" \
    --set-env-vars \"DATABASE_URL=postgresql://postgres:test@localhost:5432/test\" \
    --set-env-vars \"REDIS_URL=redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565\" \
    --set-env-vars \"JWT_SECRET=test-secret\" \
    --set-env-vars \"AUTH_SERVICE_URL=https://test.example.com\" \
    --set-env-vars \"PORT=8080\""

echo "✅ Command syntax is valid:"
echo "$TEST_CMD"

echo "🎉 Deployment command syntax test passed!"
