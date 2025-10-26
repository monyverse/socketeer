# Frontend Integration with Socketeer

This document describes how to integrate the Orbitex frontend with the Socketeer WebSocket server.

## Overview

The Orbitex frontend uses multiple WebSocket client implementations. Socketeer can work with all of them by providing the correct WebSocket endpoints and message formats.

## Configuration

### Environment Variables

Add these to your frontend `.env.local` file:

```bash
# WebSocket URLs
NEXT_PUBLIC_WS_URL=ws://localhost:8080/public
NEXT_PUBLIC_WS_PRIVATE_URL=ws://localhost:8080/private

# API and Auth URLs
NEXT_PUBLIC_API_URL=http://localhost:3000
NEXT_PUBLIC_AUTH_SERVICE_URL=http://localhost:3001/api/v2/identity
```

### WebSocket Endpoints

Socketeer provides three main endpoints:

1. **Public Endpoint**: `ws://localhost:8080/public`
   - No authentication required
   - Access to public market data
   - Orderbook, trades, tickers

2. **Private Endpoint**: `ws://localhost:8080/private`
   - JWT authentication required
   - User-specific data
   - Order updates, balance changes

3. **Root Endpoint**: `ws://localhost:8080/`
   - Fallback endpoint (same as public)

## Message Protocol

### Subscription Messages

Subscribe to market data streams:

```javascript
// Subscribe to multiple streams
const subscribeMessage = {
  event: "subscribe",
  streams: ["btcusd.trades", "ethusd.orderbook", "btcusd.ticker"]
};

websocket.send(JSON.stringify(subscribeMessage));
```

### Unsubscription Messages

```javascript
// Unsubscribe from streams
const unsubscribeMessage = {
  event: "unsubscribe",
  streams: ["btcusd.trades"]
};

websocket.send(JSON.stringify(unsubscribeMessage));
```

### Stream Naming Convention

- **Trades**: `{market}.trades` (e.g., `btcusd.trades`)
- **Orderbook**: `{market}.orderbook` or `{market}.ob-inc` for incremental updates
- **Ticker**: `{market}.ticker`
- **Klines**: `{market}.klines` or `{market}.klines-{interval}`

## Frontend WebSocket Client Adaptation

### 1. Update WebSocket URL Configuration

In your existing WebSocket clients, update the URL to point to Socketeer:

```typescript
// In src/lib/api/websocket.ts
const wsUrl = env.NEXT_PUBLIC_WS_URL; // ws://localhost:8080/public
```

### 2. Authentication for Private Streams

For private streams, include JWT token in headers:

```typescript
// For private connections
const wsUrl = env.NEXT_PUBLIC_WS_PRIVATE_URL; // ws://localhost:8080/private
const ws = new WebSocket(wsUrl, [], {
  headers: {
    'Authorization': `Bearer ${jwtToken}`
  }
});
```

### 3. Message Format Adaptation

Socketeer expects messages in this format:

```typescript
interface SocketeerMessage {
  event: 'subscribe' | 'unsubscribe';
  streams: string[];
}
```

If your frontend uses a different format, create an adapter:

```typescript
class SocketeerAdapter {
  private ws: WebSocket;

  constructor(url: string, token?: string) {
    const headers = token ? { 'Authorization': `Bearer ${token}` } : {};
    this.ws = new WebSocket(url, [], { headers });
  }

  subscribe(channels: string[]) {
    const message = {
      event: 'subscribe',
      streams: channels
    };
    this.ws.send(JSON.stringify(message));
  }

  unsubscribe(channels: string[]) {
    const message = {
      event: 'unsubscribe',
      streams: channels
    };
    this.ws.send(JSON.stringify(message));
  }
}
```

## Integration Examples

### 1. Basic Market Data Connection

```typescript
// Connect to public market data
const ws = new WebSocket('ws://localhost:8080/public');

ws.onopen = () => {
  // Subscribe to BTC/USD trades and orderbook
  ws.send(JSON.stringify({
    event: 'subscribe',
    streams: ['btcusd.trades', 'btcusd.ob-inc']
  }));
};

ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log('Market data:', data);
};
```

### 2. Private User Data Connection

```typescript
// Connect to private user data
const token = localStorage.getItem('jwt_token');
const ws = new WebSocket('ws://localhost:8080/private', [], {
  headers: {
    'Authorization': `Bearer ${token}`
  }
});

ws.onopen = () => {
  // Subscribe to user-specific streams
  ws.send(JSON.stringify({
    event: 'subscribe',
    streams: ['order', 'trade', 'balance']
  }));
};
```

### 3. React Hook Integration

```typescript
import { useEffect, useState } from 'react';

export function useSocketeerWebSocket(url: string, token?: string) {
  const [ws, setWs] = useState<WebSocket | null>(null);
  const [connected, setConnected] = useState(false);
  const [lastMessage, setLastMessage] = useState<any>(null);

  useEffect(() => {
    const headers = token ? { 'Authorization': `Bearer ${token}` } : {};
    const websocket = new WebSocket(url, [], { headers });

    websocket.onopen = () => {
      setConnected(true);
      setWs(websocket);
    };

    websocket.onclose = () => {
      setConnected(false);
      setWs(null);
    };

    websocket.onmessage = (event) => {
      const data = JSON.parse(event.data);
      setLastMessage(data);
    };

    return () => {
      websocket.close();
    };
  }, [url, token]);

  const subscribe = (streams: string[]) => {
    if (ws && connected) {
      ws.send(JSON.stringify({
        event: 'subscribe',
        streams
      }));
    }
  };

  const unsubscribe = (streams: string[]) => {
    if (ws && connected) {
      ws.send(JSON.stringify({
        event: 'unsubscribe',
        streams
      }));
    }
  };

  return { connected, lastMessage, subscribe, unsubscribe };
}
```

## Testing Frontend Integration

### 1. Start Socketeer

```bash
cd socketeer
./scripts/start-orbitex-integration.sh
```

### 2. Test WebSocket Connection

```bash
# Install wscat for testing
npm install -g wscat

# Test public connection
wscat --connect ws://localhost:8080/public

# Send subscription message
{"event":"subscribe","streams":["btcusd.trades"]}
```

### 3. Frontend Development

Update your frontend environment:

```bash
# In your frontend directory
echo "NEXT_PUBLIC_WS_URL=ws://localhost:8080/public" >> .env.local
echo "NEXT_PUBLIC_WS_PRIVATE_URL=ws://localhost:8080/private" >> .env.local
```

Start your frontend development server:

```bash
npm run dev
```

## Troubleshooting

### Common Issues

1. **CORS Errors**: Ensure `API_CORS_ORIGINS` includes your frontend URL
2. **Authentication Failures**: Check JWT token format and public key configuration
3. **Connection Refused**: Verify Socketeer is running on the correct port
4. **Message Format Errors**: Ensure messages follow the expected JSON structure

### Debug Mode

Enable debug logging in Socketeer:

```bash
export LOG_LEVEL=debug
./socketeer
```

### Frontend Debug

Enable WebSocket logging in your browser console:

```javascript
// In browser console
localStorage.setItem('debug', 'websocket:*');
```

## Performance Considerations

1. **Connection Pooling**: Reuse WebSocket connections when possible
2. **Subscription Management**: Unsubscribe from unused streams
3. **Message Throttling**: Handle high-frequency updates efficiently
4. **Reconnection Logic**: Implement exponential backoff for reconnections

## Migration Checklist

- [ ] Update WebSocket URLs in environment configuration
- [ ] Test public market data streams
- [ ] Test private authenticated streams
- [ ] Verify subscription/unsubscription flow
- [ ] Test reconnection logic
- [ ] Update error handling for new message formats
- [ ] Performance test with high-frequency data
- [ ] Update documentation and team knowledge
