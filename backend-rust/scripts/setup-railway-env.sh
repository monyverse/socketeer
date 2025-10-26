#!/bin/bash

# Setup Railway Environment Variables for Orbitex Backend
# This script sets up the environment variables for Railway databases

set -e

echo "🚀 Setting up Railway environment variables for Orbitex Backend..."

# Railway PostgreSQL Database URL
export DATABASE_URL="postgresql://postgres:glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc@postgres.railway.internal:5432/railway"

# Railway Redis URL
export REDIS_URL="redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@redis.railway.internal:6379"

# Other environment variables
export RUN_MODE="production"
export JWT_SECRET="your-super-secret-jwt-key-change-this-in-production"
export ORBITEX_API_HOST="0.0.0.0"
export ORBITEX_API_PORT="3000"

echo "✅ Environment variables set:"
echo "   DATABASE_URL: ${DATABASE_URL:0:50}..."
echo "   REDIS_URL: ${REDIS_URL:0:50}..."
echo "   RUN_MODE: $RUN_MODE"

echo ""
echo "🧪 Testing database connections..."

# Test PostgreSQL connection
echo "Testing PostgreSQL connection..."
if command -v psql &> /dev/null; then
    # Extract connection details
    DB_HOST="postgres.railway.internal"
    DB_PORT="5432"
    DB_NAME="railway"
    DB_USER="postgres"
    DB_PASS="glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc"
    
    # Test connection using psql
    PGPASSWORD="$DB_PASS" psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -c "SELECT version();" > /dev/null 2>&1
    if [ $? -eq 0 ]; then
        echo "✅ PostgreSQL connection successful!"
    else
        echo "❌ PostgreSQL connection failed"
    fi
else
    echo "⚠️  psql not found, skipping PostgreSQL connection test"
fi

# Test Redis connection
echo "Testing Redis connection..."
if command -v redis-cli &> /dev/null; then
    # Extract Redis connection details
    REDIS_HOST="redis.railway.internal"
    REDIS_PORT="6379"
    REDIS_PASS="vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG"
    
    # Test connection using redis-cli
    redis-cli -h "$REDIS_HOST" -p "$REDIS_PORT" -a "$REDIS_PASS" ping > /dev/null 2>&1
    if [ $? -eq 0 ]; then
        echo "✅ Redis connection successful!"
    else
        echo "❌ Redis connection failed"
    fi
else
    echo "⚠️  redis-cli not found, skipping Redis connection test"
fi

echo ""
echo "🎯 Next steps:"
echo "1. Build the application: cargo build --release"
echo "2. Run with Railway environment: ./target/release/orbitex-backend"
echo "3. Or deploy to Railway: railway up"
echo ""
echo "📝 To make these environment variables permanent, add them to your shell profile:"
echo "   echo 'export DATABASE_URL=\"$DATABASE_URL\"' >> ~/.zshrc"
echo "   echo 'export REDIS_URL=\"$REDIS_URL\"' >> ~/.zshrc"
echo "   echo 'export RUN_MODE=\"production\"' >> ~/.zshrc"
echo "   echo 'export JWT_SECRET=\"$JWT_SECRET\"' >> ~/.zshrc"
