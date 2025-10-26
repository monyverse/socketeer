#!/bin/bash

# Set variables
PROJECT_ID="nice-azimuth-310713"
SERVICE_NAME="orbitex-auth-service"
REGION="us-central1"
IMAGE_NAME="gcr.io/$PROJECT_ID/$SERVICE_NAME"

echo "🚀 Deploying Auth Service to Google Cloud Run..."

# Build the Docker image
echo "📦 Building Docker image..."
docker build --platform linux/amd64 -t $IMAGE_NAME ./auth-service

# Push the image to Google Container Registry
echo "⬆️ Pushing image to Google Container Registry..."
docker push $IMAGE_NAME

# Deploy to Cloud Run
echo "🌐 Deploying to Cloud Run..."
gcloud run deploy $SERVICE_NAME \
  --image $IMAGE_NAME \
  --platform managed \
  --region $REGION \
  --project $PROJECT_ID \
  --allow-unauthenticated \
  --port 8080 \
  --memory 512Mi \
  --cpu 1 \
  --max-instances 10 \
  --port 8080

echo "✅ Auth Service deployed successfully!"
echo "🌍 Service URL: https://$SERVICE_NAME-$PROJECT_ID.$REGION.run.app"
