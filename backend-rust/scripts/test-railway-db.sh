#!/bin/bash

# Test Railway Database Connections
# This script tests the connection to Railway PostgreSQL and Redis databases

set -e

echo "🧪 Testing Railway Database Connections..."

# Check if environment variables are set
if [ -z "$DATABASE_URL" ]; then
    echo "❌ DATABASE_URL environment variable is not set"
    echo "Please set it with: export DATABASE_URL='your-railway-postgres-url'"
    exit 1
fi

if [ -z "$REDIS_URL" ]; then
    echo "❌ REDIS_URL environment variable is not set"
    echo "Please set it with: export REDIS_URL='your-railway-redis-url'"
    exit 1
fi

echo "✅ Environment variables are set"

# Test PostgreSQL connection
echo ""
echo "🔍 Testing PostgreSQL connection..."
if command -v psql &> /dev/null; then
    # Extract connection details from DATABASE_URL
    # Format: postgresql://username:password@host:port/database
    DB_URL=$(echo $DATABASE_URL | sed 's/postgresql:\/\///')
    USER_PASS=$(echo $DB_URL | cut -d@ -f1)
    HOST_PORT_DB=$(echo $DB_URL | cut -d@ -f2)
    
    USER=$(echo $USER_PASS | cut -d: -f1)
    PASSWORD=$(echo $USER_PASS | cut -d: -f2)
    HOST=$(echo $HOST_PORT_DB | cut -d: -f1)
    PORT=$(echo $HOST_PORT_DB | cut -d: -f2 | cut -d/ -f1)
    DATABASE=$(echo $HOST_PORT_DB | cut -d/ -f2)
    
    echo "Testing connection to: $HOST:$PORT/$DATABASE"
    
    # Test connection
    PGPASSWORD=$PASSWORD psql -h $HOST -p $PORT -U $USER -d $DATABASE -c "SELECT version();" 2>/dev/null
    if [ $? -eq 0 ]; then
        echo "✅ PostgreSQL connection successful!"
    else
        echo "❌ PostgreSQL connection failed"
        exit 1
    fi
else
    echo "⚠️  psql not found, skipping PostgreSQL connection test"
fi

# Test Redis connection
echo ""
echo "🔍 Testing Redis connection..."
if command -v redis-cli &> /dev/null; then
    # Extract connection details from REDIS_URL
    # Format: redis://username:password@host:port
    REDIS_URL_CLEAN=$(echo $REDIS_URL | sed 's/redis:\/\///')
    
    if [[ $REDIS_URL_CLEAN == *"@"* ]]; then
        # Has authentication
        AUTH_PART=$(echo $REDIS_URL_CLEAN | cut -d@ -f1)
        HOST_PORT=$(echo $REDIS_URL_CLEAN | cut -d@ -f2)
        
        USERNAME=$(echo $AUTH_PART | cut -d: -f1)
        PASSWORD=$(echo $AUTH_PART | cut -d: -f2)
        HOST=$(echo $HOST_PORT | cut -d: -f1)
        PORT=$(echo $HOST_PORT | cut -d: -f2)
        
        echo "Testing connection to: $HOST:$PORT (with auth)"
        redis-cli -h $HOST -p $PORT -a $PASSWORD ping 2>/dev/null
    else
        # No authentication
        HOST=$(echo $REDIS_URL_CLEAN | cut -d: -f1)
        PORT=$(echo $REDIS_URL_CLEAN | cut -d: -f2)
        
        echo "Testing connection to: $HOST:$PORT (no auth)"
        redis-cli -h $HOST -p $PORT ping 2>/dev/null
    fi
    
    if [ $? -eq 0 ]; then
        echo "✅ Redis connection successful!"
    else
        echo "❌ Redis connection failed"
        exit 1
    fi
else
    echo "⚠️  redis-cli not found, skipping Redis connection test"
fi

echo ""
echo "🎉 All database connection tests passed!"
echo ""
echo "🚀 You can now run the application with Railway databases:"
echo "   RUN_MODE=production cargo run"
echo ""
echo "📋 Or deploy to Railway:"
echo "   railway up"
