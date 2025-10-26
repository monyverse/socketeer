#!/bin/bash

# Render Deployment Script for Orbitex Backend
# This script helps deploy the Rust backend to Render

set -e

echo "🚀 Starting Render deployment for Orbitex Backend..."

# Check if render CLI is installed
if ! command -v render &> /dev/null; then
    echo "❌ Render CLI is not installed. Please install it first:"
    echo "   curl -s https://api.render.com/downloads/install-render-cli.sh | bash"
    echo "   Or visit: https://render.com/docs/deploy-create-a-render-cli"
    exit 1
fi

# Check if user is logged in to Render
if ! render whoami &> /dev/null; then
    echo "❌ Not logged in to Render. Please login first:"
    echo "   render login"
    exit 1
fi

echo "✅ Render CLI is installed and user is logged in"

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ] || [ ! -f "Dockerfile" ] || [ ! -f "render.yaml" ]; then
    echo "❌ Missing required files. Please run this script from the backend-rust directory."
    exit 1
fi

echo "✅ All required files found"

# Test the build locally
echo "🔨 Testing local build..."
if cargo build --release; then
    echo "✅ Local build successful"
else
    echo "❌ Local build failed. Please fix compilation errors before deploying."
    exit 1
fi

echo "✅ Application build test completed"

# Deploy to Render
echo "🚀 Deploying to Render..."
echo "   This will create the following services:"
echo "   - orbitex-postgres (PostgreSQL database)"
echo "   - orbitex-redis (Redis database)"
echo "   - orbitex-backend (Main API service)"
echo ""

read -p "Do you want to proceed with the deployment? (y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    echo "🔄 Starting deployment..."
    
    # Deploy using render.yaml
    render deploy --file render.yaml
    
    echo ""
    echo "✅ Deployment completed!"
    echo ""
    echo "📋 Next steps:"
    echo "1. Check your Render dashboard for the deployment status"
    echo "2. Update the AUTH_SERVICE_URL in the environment variables"
    echo "3. Test the API endpoints"
    echo "4. Set up custom domains if needed"
    echo ""
    echo "🔗 Your services will be available at:"
    echo "   - Main API: https://orbitex-backend.onrender.com"
    echo "   - Health check: https://orbitex-backend.onrender.com/health"
    echo ""
    echo "📊 Monitor your deployment at: https://dashboard.render.com"
else
    echo "❌ Deployment cancelled"
    exit 0
fi
