#!/usr/bin/env node

const WebSocket = require('ws');

console.log('🧪 Testing Trade Page Integration...');

async function testAPI() {
  console.log('\n📡 Testing API Endpoints...');
  
  try {
    const response = await fetch('http://localhost:3333/api/api_v2/public/markets');
    const data = await response.json();
    console.log('✅ Markets API:', data.length > 0 ? `${data.length} markets found` : 'No markets');
    
    const healthResponse = await fetch('http://localhost:3333/api/api_v2/health');
    const healthData = await healthResponse.json();
    console.log('✅ Health Check:', healthData.status === 'ok' ? 'OK' : 'Failed');
    
    return true;
  } catch (error) {
    console.log('❌ API Error:', error.message);
    return false;
  }
}

async function testWebSocket() {
  console.log('\n🔌 Testing WebSocket Connection...');
  
  return new Promise((resolve) => {
    const ws = new WebSocket('ws://localhost:8081/public');
    let resolved = false;
    
    const timeout = setTimeout(() => {
      if (!resolved) {
        resolved = true;
        console.log('❌ WebSocket: Connection timeout');
        ws.close();
        resolve(false);
      }
    }, 5000);
    
    ws.on('open', () => {
      console.log('✅ WebSocket: Connected successfully');
      
      // Test subscription
      const subscribeMessage = {
        event: 'subscribe',
        streams: ['btcusdc.ticker', 'btcusdc.trades']
      };
      
      ws.send(JSON.stringify(subscribeMessage));
      console.log('📤 WebSocket: Sent subscription request');
    });
    
    ws.on('message', (data) => {
      try {
        const message = JSON.parse(data);
        console.log('📥 WebSocket: Received message:', JSON.stringify(message, null, 2));
        
        if (message.success && message.success.message === 'subscribed') {
          console.log('✅ WebSocket: Subscription successful');
          if (!resolved) {
            resolved = true;
            clearTimeout(timeout);
            ws.close();
            resolve(true);
          }
        }
      } catch (e) {
        console.log('📥 WebSocket: Received raw message:', data.toString());
      }
    });
    
    ws.on('error', (error) => {
      console.log('❌ WebSocket Error:', error.message);
      if (!resolved) {
        resolved = true;
        clearTimeout(timeout);
        resolve(false);
      }
    });
    
    ws.on('close', () => {
      console.log('🔌 WebSocket: Connection closed');
      if (!resolved) {
        resolved = true;
        clearTimeout(timeout);
        resolve(false);
      }
    });
  });
}

async function testTradePage() {
  console.log('\n🌐 Testing Trade Page...');
  
  try {
    const response = await fetch('http://localhost:3000/trade');
    const status = response.status;
    const contentType = response.headers.get('content-type');
    
    console.log('✅ Trade Page:', `HTTP ${status}`, contentType?.includes('text/html') ? '(HTML)' : '(Non-HTML)');
    
    if (status === 200) {
      const html = await response.text();
      const hasReactRoot = html.includes('__next') || html.includes('react');
      console.log('✅ React App:', hasReactRoot ? 'Detected' : 'Not detected');
      return true;
    }
    
    return false;
  } catch (error) {
    console.log('❌ Trade Page Error:', error.message);
    return false;
  }
}

async function runTests() {
  console.log('🚀 Starting Integration Tests...\n');
  
  const results = {
    api: await testAPI(),
    websocket: await testWebSocket(),
    tradePage: await testTradePage()
  };
  
  console.log('\n📊 Test Results:');
  console.log('================');
  console.log('API Endpoints:', results.api ? '✅ PASS' : '❌ FAIL');
  console.log('WebSocket:', results.websocket ? '✅ PASS' : '❌ FAIL');
  console.log('Trade Page:', results.tradePage ? '✅ PASS' : '❌ FAIL');
  
  const allPassed = Object.values(results).every(result => result);
  
  console.log('\n🎯 Overall Status:', allPassed ? '✅ ALL TESTS PASSED' : '❌ SOME TESTS FAILED');
  
  if (allPassed) {
    console.log('\n🎉 Trade page integration is working correctly!');
    console.log('🔗 You can now access: http://localhost:3000/trade');
  } else {
    console.log('\n⚠️  Some issues detected. Check the logs above for details.');
  }
  
  process.exit(allPassed ? 0 : 1);
}

// Add fetch polyfill for Node.js
if (typeof fetch === 'undefined') {
  global.fetch = require('node-fetch');
}

runTests().catch(console.error);
