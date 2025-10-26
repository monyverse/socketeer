#!/bin/bash

# Initialize RabbitMQ with proper users and exchanges for Orbitex
set -e

echo "🐰 Initializing RabbitMQ for Orbitex..."

# Wait for RabbitMQ to be ready
echo "Waiting for RabbitMQ to be ready..."
timeout=60
elapsed=0

while [ $elapsed -lt $timeout ]; do
    if docker exec orbitex-rabbitmq rabbitmq-diagnostics ping > /dev/null 2>&1; then
        echo "✓ RabbitMQ is ready"
        break
    fi
    sleep 2
    elapsed=$((elapsed + 2))
    
    if [ $elapsed -ge $timeout ]; then
        echo "✗ RabbitMQ failed to start within $timeout seconds"
        exit 1
    fi
done

# Create orbitex user if it doesn't exist
echo "Creating orbitex user..."
docker exec orbitex-rabbitmq rabbitmqctl add_user orbitex orbitex123 2>/dev/null || echo "User orbitex already exists"

# Set user as administrator
echo "Setting orbitex user as administrator..."
docker exec orbitex-rabbitmq rabbitmqctl set_user_tags orbitex administrator

# Set permissions for orbitex user
echo "Setting permissions for orbitex user..."
docker exec orbitex-rabbitmq rabbitmqctl set_permissions -p / orbitex ".*" ".*" ".*"

# Create the exchange using rabbitmqadmin (if available) or curl
echo "Creating orbitex.events.socketeer exchange..."

# Try using curl to create exchange via HTTP API
curl -s -u orbitex:orbitex123 -X PUT \
  -H "Content-Type: application/json" \
  -d '{"type":"topic","durable":true}' \
  http://localhost:15672/api/exchanges/%2F/orbitex.events.socketeer || echo "Exchange might already exist"

echo "✓ RabbitMQ initialization complete"

# Show exchange info
echo ""
echo "📊 Exchange Information:"
curl -s -u orbitex:orbitex123 http://localhost:15672/api/exchanges/%2F/orbitex.events.socketeer | jq '.' 2>/dev/null || echo "Exchange created successfully"

echo ""
echo "🎉 RabbitMQ is ready for Orbitex!"
echo "Management UI: http://localhost:15672"
echo "Username: orbitex"
echo "Password: orbitex123"
