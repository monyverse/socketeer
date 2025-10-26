# Trade Page Testing Guide

## Quick Start

1. **Start Backend** (if not already running):
   ```bash
   cd orbitex-clean
   bundle exec rails s -p 3333
   ```

2. **Start Frontend** (if not already running):
   ```bash
   cd frontend
   npm run dev
   ```

3. **Access Trading Page**:
   - Open browser to: http://localhost:3000/trade
   - Monitor browser console for React Query logs

## What to Test

### 1. Public Data (No Auth Required)

✅ **Market Selector**
- Click the market selector button in top status bar
- Verify list of markets appears (btcusdt, ethusdt, etc.)
- Switch between markets
- Confirm ticker data updates when switching

✅ **Price Display**
- Check current price displays correctly
- Verify 24h price change percentage shows
- Confirm price color (green for positive, red for negative)

✅ **Order Book**
- Verify bids (green) and asks (red) display
- Check spread calculation
- Click on prices to populate order form
- Test tab switching between "Order Book" and "Recent Trades"

✅ **Chart**
- Verify TradingView chart renders
- Test timeframe switching (1m, 5m, 15m, 30m, 1h, 4h, 1d, 1w)
- Check market stats display (price, high, low, volume)
- Note: Chart may show mock data if no k-line history exists

✅ **Market Data Panel**
- Verify last price displays
- Check bid/ask spread
- Confirm 24h high/low values
- Test volume display

### 2. Authenticated Data (Sign In Required)

✅ **Account Balances**
- Sign in to the application
- Verify balances load in order form
- Check total balance displays in status bar
- Confirm currency balances are accurate

✅ **Order Submission**
- Fill out order form (price, size)
- Verify percentage buttons work (25%, 50%, 75%, 100%)
- Test validation (insufficient balance, invalid price, etc.)
- Submit a test order
- Check for success/error toast notification

✅ **Order Types**
- Test Market orders (no price required)
- Test Limit orders (price required)
- Verify order type selector works

### 3. Real-time Updates (WebSocket)

✅ **Live Data**
- Monitor ticker updates (every 5 seconds)
- Check order book real-time changes
- Verify trade feed updates
- Confirm "Live" indicators show active connection

## Expected Console Output

### Successful Load
```
[API Client] Making request to: http://127.0.0.1:3333/api/api_v2/public/markets
[API Client] Response received: 200 OK
Markets response: [{id: "btcusdt", name: "BTC/USDT", ...}, ...]
useMarkets query state: {status: "success", ...}
```

### Data Flow
```
1. usePublicMarkets() fetches → Array of 2 markets
2. usePublicTickers() fetches → Array of 2 tickers  
3. useOrderBook('btcusdt') → {asks: [...], bids: [...]}
4. Component renders with real data
```

## Troubleshooting

### Issue: "Loading..." never disappears
**Solution**: Check browser console for API errors. Verify backend is running on port 3333.

### Issue: Order submission fails
**Solution**: 
1. Verify you're signed in (check top status bar)
2. Confirm you have sufficient balance
3. Check browser console for error details
4. Verify token in localStorage: `localStorage.getItem('access_token')`

### Issue: Order book shows mock data
**Solution**: This is expected if no real orders exist. Place some test orders to see real data.

### Issue: Chart shows mock data
**Solution**: K-line data requires trade history. System falls back to mock data if no trades exist yet.

### Issue: WebSocket not connecting
**Solution**: Ensure socketeer service is running on port 8081:
```bash
cd socketeer
go run cmd/socketeer/main.go
```

## API Endpoints Used

| Component | Endpoint | Method | Auth Required |
|-----------|----------|--------|---------------|
| Market List | `/api/api_v2/public/markets` | GET | No |
| Tickers | `/api/api_v2/public/markets/tickers` | GET | No |
| Single Ticker | `/api/api_v2/public/markets/:market/tickers` | GET | No |
| Order Book | `/api/api_v2/public/markets/:market/depth` | GET | No |
| Market Trades | `/api/api_v2/public/markets/:market/trades` | GET | No |
| K-line | `/api/api_v2/public/markets/:market/k-line` | GET | No |
| Balances | `/api/api_v2/account/balances` | GET | Yes |
| Create Order | `/api/api_v2/market/orders` | POST | Yes |

## Success Indicators

✅ No errors in browser console
✅ Market selector populates with real markets
✅ Ticker data displays current prices
✅ Order book shows bids and asks
✅ Balance data loads when authenticated
✅ Order form validates correctly
✅ Market switching works smoothly
✅ Real-time updates occur (WebSocket connected)

## Known Limitations

1. **Empty K-line Data**: No historical data until trades occur
2. **Empty Recent Trades**: No trades until orders match
3. **Mock Chart Data**: Falls back to generated data if no real data
4. **Order Book**: May show limited orders if order book is sparse

## Development Tips

1. **Check React Query DevTools**: Install React Query DevTools browser extension
2. **Monitor Network Tab**: Watch API calls in browser DevTools
3. **Check WebSocket**: Look for WS connection in Network tab
4. **View State**: Use React DevTools to inspect component state
5. **API Logs**: Check `orbitex-clean` logs for backend processing

## Next Steps After Testing

If everything works:
1. ✅ Trading page loads successfully
2. ✅ Real market data displays
3. ✅ Order book updates
4. ✅ Orders can be placed (when authenticated)

Ready for production deployment! 🚀

