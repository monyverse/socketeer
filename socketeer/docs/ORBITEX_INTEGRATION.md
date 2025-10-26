# Socketeer Integration with Orbitex Backend

This document describes how Socketeer integrates with the Orbitex trading platform backend.

## Overview

Socketeer is a high-performance WebSocket server that receives messages from RabbitMQ and broadcasts them to connected WebSocket clients. It replaces the Ruby-based Ranger with a Go implementation for better performance and lower memory usage.

## Architecture

```
Orbitex Backend → RabbitMQ → Socketeer → WebSocket Clients
```

## Message Flow

1. **Backend Publishing**: The Orbitex backend publishes messages to RabbitMQ using specific routing keys
2. **Message Consumption**: Socketeer consumes messages from RabbitMQ exchanges
3. **WebSocket Broadcasting**: Socketeer broadcasts messages to subscribed WebSocket clients

## Routing Key Format

Socketeer expects messages with routing keys in the following formats:

### Public Messages
- Format: `public.{market}.{event}`
- Example: `public.btcusd.trade`, `public.ethusd.orderbook`
- Available to all clients (authenticated and anonymous)

### Private Messages
- Format: `private.{user_id}.{event}`
- Example: `private.USER123.order`, `private.USER123.balance`
- Only available to authenticated users

### Prefixed Messages (RBAC)
- Format: `{prefix}.{market}.{event}`
- Example: `admin.btcusd.system`, `accounting.all.report`
- Restricted based on user roles

## Backend Integration

### RabbitMQ Configuration

The backend should publish to the exchange: `orbitex.events.socketeer`

```rust
// Example backend publishing code
channel.basic_publish(
    "orbitex.events.socketeer",  // exchange
    "public.btcusd.trade",   // routing key
    BasicPublishOptions::default(),
    &message_json.as_bytes(),
    BasicProperties::default(),
).await?;
```

### Message Format

Messages should be JSON formatted:

```json
{
  "market": "btcusd",
  "price": "50000.00",
  "quantity": "0.1",
  "side": "buy",
  "timestamp": 1640995200
}
```

## WebSocket Client Connection

### Public Streams
```javascript
const ws = new WebSocket('ws://localhost:8080/public');
```

### Private Streams (requires JWT)
```javascript
const ws = new WebSocket('ws://localhost:8080/private', [], {
  headers: {
    'Authorization': 'Bearer YOUR_JWT_TOKEN'
  }
});
```

### Subscription Messages

Subscribe to streams:
```json
{
  "event": "subscribe",
  "streams": ["btcusd.trades", "ethusd.orderbook"]
}
```

Unsubscribe from streams:
```json
{
  "event": "unsubscribe",
  "streams": ["btcusd.trades"]
}
```

## Environment Variables

### Required Configuration
- `RANGER_HOST`: WebSocket server host (default: 0.0.0.0)
- `RANGER_PORT`: WebSocket server port (default: 8080)
- `RABBITMQ_HOST`: RabbitMQ hostname
- `RABBITMQ_PORT`: RabbitMQ port
- `RABBITMQ_USER`: RabbitMQ username
- `RABBITMQ_PASSWORD`: RabbitMQ password

### Optional Configuration
- `API_CORS_ORIGINS`: Comma-separated list of allowed origins
- `LOG_LEVEL`: Logging level (debug, info, warn, error)
- `JWT_PUBLIC_KEY`: Public key for JWT verification
- `SOCKETEER_RBAC_*`: Role-based access control configuration

## Deployment

### Docker Compose
Use the provided `docker-compose.orbitex.yml` for easy deployment:

```bash
docker-compose -f docker-compose.orbitex.yml up -d
```

### Standalone
Use the integration script:

```bash
./scripts/start-orbitex-integration.sh
```

## Monitoring

### Health Check
- Endpoint: `http://localhost:4242/metrics`
- Format: Prometheus metrics

### Key Metrics
- `socketeer_hub_clients_count`: Number of connected clients
- `socketeer_hub_subscriptions_count`: Number of active subscriptions

## Testing

### Test WebSocket Connection
```bash
# Install wscat if not available
npm install -g wscat

# Test public connection
wscat --connect ws://localhost:8080/public

# Test private connection (with JWT)
wscat --connect ws://localhost:8080/private --header "Authorization: Bearer YOUR_JWT"
```

### Test Message Publishing
Use the provided tools:

```bash
# Inject test message
go run ./tools/inject-msg/inject-msg.go -exchange orbitex.events.socketeer -key public.btcusd.trade -msg '{"price":"50000","volume":"1.0"}'
```

## Troubleshooting

### Common Issues

1. **CORS Errors**: Set `API_CORS_ORIGINS` environment variable
2. **RabbitMQ Connection**: Verify RabbitMQ is running and accessible
3. **JWT Verification**: Ensure `JWT_PUBLIC_KEY` is correctly configured
4. **Permission Denied**: Check RBAC configuration for prefixed streams

### Logs
Check logs for debugging:
```bash
tail -f logs/socketeer.log
```

## Integration Checklist

- [ ] RabbitMQ is running and accessible
- [ ] Backend is publishing to correct exchange (`orbitex.events.socketeer`)
- [ ] Routing keys follow the expected format
- [ ] JWT public key is configured for private streams
- [ ] CORS origins are configured for frontend access
- [ ] RBAC roles are configured for admin features
- [ ] Health monitoring is set up
