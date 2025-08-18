#!/bin/bash

# Railway Setup Script for Orbitex Backend
# This script helps you set up environment variables for Railway deployment

set -e

echo "🚀 Setting up Railway environment variables for Orbitex Backend..."

# Check if Railway CLI is installed
if ! command -v railway &> /dev/null; then
    echo "❌ Railway CLI is not installed. Please install it first:"
    echo "   npm install -g @railway/cli"
    echo "   Then run: railway login"
    exit 1
fi

# Check if user is logged in to Railway
if ! railway whoami &> /dev/null; then
    echo "❌ Not logged in to Railway. Please run: railway login"
    exit 1
fi

echo "✅ Railway CLI is installed and logged in"

# Get Railway project
echo "📋 Available Railway projects:"
railway projects

echo ""
echo "Please enter your Railway project ID (or create a new one with 'railway init'):"
read -p "Project ID: " PROJECT_ID

if [ -z "$PROJECT_ID" ]; then
    echo "❌ Project ID is required"
    exit 1
fi

# Set the project
railway link --project $PROJECT_ID

echo ""
echo "🔧 Setting up environment variables..."

# Database URLs (you'll need to get these from your Railway dashboard)
echo "Please enter your Railway PostgreSQL DATABASE_URL:"
echo "Format: postgresql://username:password@host:port/database"
read -p "DATABASE_URL: " DATABASE_URL

echo "Please enter your Railway Redis REDIS_URL:"
echo "Format: redis://username:password@host:port"
read -p "REDIS_URL: " REDIS_URL

# Set environment variables
echo "Setting environment variables..."

railway variables set DATABASE_URL="$DATABASE_URL"
railway variables set REDIS_URL="$REDIS_URL"

# Set other required environment variables
railway variables set RUN_MODE="production"
railway variables set JWT_SECRET="$(openssl rand -hex 32)"
railway variables set RABBITMQ_URL="amqp://guest:guest@localhost:5672"

# Optional: Set notification service variables
echo ""
echo "📧 Optional: Set up notification services (press Enter to skip)"

read -p "SMTP_HOST (e.g., smtp.gmail.com): " SMTP_HOST
if [ ! -z "$SMTP_HOST" ]; then
    read -p "SMTP_USERNAME: " SMTP_USERNAME
    read -p "SMTP_PASSWORD: " SMTP_PASSWORD
    read -p "SMTP_FROM_ADDRESS: " SMTP_FROM_ADDRESS
    
    railway variables set SMTP_HOST="$SMTP_HOST"
    railway variables set SMTP_USERNAME="$SMTP_USERNAME"
    railway variables set SMTP_PASSWORD="$SMTP_PASSWORD"
    railway variables set SMTP_FROM_ADDRESS="$SMTP_FROM_ADDRESS"
fi

# Set blockchain RPC URLs (optional)
echo ""
echo "🔗 Optional: Set up blockchain RPC URLs (press Enter to skip)"

read -p "BITCOIN_RPC_URL: " BITCOIN_RPC_URL
if [ ! -z "$BITCOIN_RPC_URL" ]; then
    railway variables set BITCOIN_RPC_URL="$BITCOIN_RPC_URL"
fi

read -p "ETHEREUM_RPC_URL: " ETHEREUM_RPC_URL
if [ ! -z "$ETHEREUM_RPC_URL" ]; then
    railway variables set ETHEREUM_RPC_URL="$ETHEREUM_RPC_URL"
fi

echo ""
echo "✅ Environment variables set successfully!"
echo ""
echo "📋 Current environment variables:"
railway variables

echo ""
echo "🚀 To deploy your application:"
echo "   1. Make sure your code is committed to git"
echo "   2. Run: railway up"
echo "   3. Or run: railway deploy"
echo ""
echo "🔍 To view logs:"
echo "   railway logs"
echo ""
echo "🌐 To open your deployed application:"
echo "   railway open"
echo ""
echo "📊 To view your Railway dashboard:"
echo "   railway dashboard"
