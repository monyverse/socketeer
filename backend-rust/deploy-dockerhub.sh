#!/bin/bash

# Docker Hub deployment script for Orbitex Backend
set -e

# Configuration
DOCKER_IMAGE_NAME="orbitex/backend"
VERSION=$(date +%Y%m%d-%H%M%S)
LATEST_TAG="latest"
VERSION_TAG="v$VERSION"

echo "🚀 Building and deploying Orbitex Backend to Docker Hub..."

# Build the Docker image
echo "📦 Building Docker image..."
docker build -t $DOCKER_IMAGE_NAME:$VERSION_TAG -t $DOCKER_IMAGE_NAME:$LATEST_TAG .

# Tag the image
echo "🏷️  Tagging images..."
docker tag $DOCKER_IMAGE_NAME:$VERSION_TAG $DOCKER_IMAGE_NAME:$LATEST_TAG

# Push to Docker Hub
echo "⬆️  Pushing to Docker Hub..."
docker push $DOCKER_IMAGE_NAME:$VERSION_TAG
docker push $DOCKER_IMAGE_NAME:$LATEST_TAG

echo "✅ Successfully deployed Orbitex Backend v$VERSION to Docker Hub!"
echo "🐳 Image: $DOCKER_IMAGE_NAME:$VERSION_TAG"
echo "🐳 Latest: $DOCKER_IMAGE_NAME:$LATEST_TAG"

# Optional: Deploy to Railway if account is upgraded
echo ""
echo "💡 To deploy to Railway:"
echo "1. Upgrade your Railway account at https://railway.com/account/plans"
echo "2. Run: railway up"
echo ""
echo "💡 To deploy to other platforms:"
echo "• Heroku: heroku container:push web"
echo "• DigitalOcean: doctl registry docker-config"
echo "• AWS ECS: aws ecs register-task-definition"
