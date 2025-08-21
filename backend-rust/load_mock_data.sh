#!/bin/bash

# Load mock data into Railway databases
echo "🚀 Loading mock data into Railway databases..."

# Railway PostgreSQL connection details
POSTGRES_URL="postgresql://postgres:glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc@hopper.proxy.rlwy.net:47945/railway"
REDIS_URL="redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565"

echo "📊 Loading markets and market data into PostgreSQL..."

# Run the migration
psql "$POSTGRES_URL" -f migrations/001_create_markets.sql

if [ $? -eq 0 ]; then
    echo "✅ Successfully loaded markets data into PostgreSQL"
else
    echo "❌ Failed to load markets data into PostgreSQL"
    exit 1
fi

# Fix market data table
echo "🔧 Fixing market data table..."
psql "$POSTGRES_URL" -f migrations/002_fix_market_data.sql

if [ $? -eq 0 ]; then
    echo "✅ Successfully fixed market data table"
else
    echo "❌ Failed to fix market data table"
    exit 1
fi

echo "🔍 Verifying PostgreSQL data was loaded..."

# Check if markets were created
MARKET_COUNT=$(psql "$POSTGRES_URL" -t -c "SELECT COUNT(*) FROM markets;" | xargs)
echo "📈 Found $MARKET_COUNT markets in PostgreSQL"

# Check if market data was created
DATA_COUNT=$(psql "$POSTGRES_URL" -t -c "SELECT COUNT(*) FROM market_data;" | xargs)
echo "📊 Found $DATA_COUNT market data records in PostgreSQL"

# List the markets
echo "📋 Available markets in PostgreSQL:"
psql "$POSTGRES_URL" -c "SELECT name, base_currency, quote_currency, state FROM markets ORDER BY name;"

echo ""
echo "🔴 Loading market data into Redis..."

# Load market data into Redis using redis-cli
# First, let's check if redis-cli is available
if command -v redis-cli &> /dev/null; then
    echo "📊 Loading market data into Redis..."
    
    # Load markets list
    redis-cli -u "$REDIS_URL" DEL "markets:list"
    redis-cli -u "$REDIS_URL" SADD "markets:list" "BTC-USD" "ETH-USD" "SOL-USD" "ADA-USD" "DOT-USD" "LINK-USD" "UNI-USD" "MATIC-USD" "AVAX-USD" "ATOM-USD"
    
    # Load market data for each market
    declare -A market_prices=(
        ["BTC-USD"]="45000.00"
        ["ETH-USD"]="3200.00"
        ["SOL-USD"]="150.00"
        ["ADA-USD"]="0.50"
        ["DOT-USD"]="7.50"
        ["LINK-USD"]="15.00"
        ["UNI-USD"]="8.00"
        ["MATIC-USD"]="0.80"
        ["AVAX-USD"]="25.00"
        ["ATOM-USD"]="12.00"
    )
    
    declare -A market_highs=(
        ["BTC-USD"]="45500.00"
        ["ETH-USD"]="3250.00"
        ["SOL-USD"]="155.00"
        ["ADA-USD"]="0.52"
        ["DOT-USD"]="7.60"
        ["LINK-USD"]="15.20"
        ["UNI-USD"]="8.10"
        ["MATIC-USD"]="0.82"
        ["AVAX-USD"]="25.50"
        ["ATOM-USD"]="12.20"
    )
    
    declare -A market_lows=(
        ["BTC-USD"]="44500.00"
        ["ETH-USD"]="3150.00"
        ["SOL-USD"]="145.00"
        ["ADA-USD"]="0.48"
        ["DOT-USD"]="7.40"
        ["LINK-USD"]="14.80"
        ["UNI-USD"]="7.90"
        ["MATIC-USD"]="0.78"
        ["AVAX-USD"]="24.50"
        ["ATOM-USD"]="11.80"
    )
    
    declare -A market_bids=(
        ["BTC-USD"]="44990.00"
        ["ETH-USD"]="3195.00"
        ["SOL-USD"]="149.50"
        ["ADA-USD"]="0.499"
        ["DOT-USD"]="7.49"
        ["LINK-USD"]="14.99"
        ["UNI-USD"]="7.99"
        ["MATIC-USD"]="0.799"
        ["AVAX-USD"]="24.99"
        ["ATOM-USD"]="11.99"
    )
    
    declare -A market_asks=(
        ["BTC-USD"]="45010.00"
        ["ETH-USD"]="3205.00"
        ["SOL-USD"]="150.50"
        ["ADA-USD"]="0.501"
        ["DOT-USD"]="7.51"
        ["LINK-USD"]="15.01"
        ["UNI-USD"]="8.01"
        ["MATIC-USD"]="0.801"
        ["AVAX-USD"]="25.01"
        ["ATOM-USD"]="12.01"
    )
    
    for market in "${!market_prices[@]}"; do
        echo "📊 Loading $market data into Redis..."
        
        # Set market data as JSON
        market_data=$(cat <<EOF
{
  "market": "$market",
  "last_price": "${market_prices[$market]}",
  "last_quantity": "1.0",
  "high": "${market_highs[$market]}",
  "low": "${market_lows[$market]}",
  "volume": "1000.0",
  "change": "500.0",
  "change_percent": "1.1",
  "bid": "${market_bids[$market]}",
  "ask": "${market_asks[$market]}",
  "timestamp": "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
}
EOF
)
        
        # Store market data in Redis
        redis-cli -u "$REDIS_URL" SET "market:$market:data" "$market_data"
        redis-cli -u "$REDIS_URL" SET "market:$market:last_price" "${market_prices[$market]}"
        redis-cli -u "$REDIS_URL" SET "market:$market:bid" "${market_bids[$market]}"
        redis-cli -u "$REDIS_URL" SET "market:$market:ask" "${market_asks[$market]}"
        
        # Set expiration (24 hours)
        redis-cli -u "$REDIS_URL" EXPIRE "market:$market:data" 86400
        redis-cli -u "$REDIS_URL" EXPIRE "market:$market:last_price" 86400
        redis-cli -u "$REDIS_URL" EXPIRE "market:$market:bid" 86400
        redis-cli -u "$REDIS_URL" EXPIRE "market:$market:ask" 86400
        
        echo "✅ Loaded $market data into Redis"
    done
    
    # Set markets list expiration
    redis-cli -u "$REDIS_URL" EXPIRE "markets:list" 86400
    
    echo "🔍 Verifying Redis data..."
    REDIS_MARKET_COUNT=$(redis-cli -u "$REDIS_URL" SCARD "markets:list")
    echo "📈 Found $REDIS_MARKET_COUNT markets in Redis"
    
    echo "📋 Available markets in Redis:"
    redis-cli -u "$REDIS_URL" SMEMBERS "markets:list"
    
else
    echo "⚠️  redis-cli not found, skipping Redis data loading"
    echo "   You can install redis-cli or load Redis data manually"
fi

echo ""
echo "🎉 Mock data loading complete!"
echo ""
echo "📊 Summary:"
echo "   PostgreSQL: $MARKET_COUNT markets, $DATA_COUNT market data records"
if command -v redis-cli &> /dev/null; then
    echo "   Redis: $REDIS_MARKET_COUNT markets loaded"
else
    echo "   Redis: Skipped (redis-cli not available)"
fi
echo ""
echo "Next steps:"
echo "1. Start the backend: cargo run"
echo "2. Test the API endpoints"
echo "3. Continue with integration testing"
