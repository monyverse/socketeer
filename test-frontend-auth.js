#!/usr/bin/env node

// Test script to verify frontend authentication with orbisigner
const https = require('https');
const http = require('http');

console.log('🔐 Testing Frontend Authentication Integration');
console.log('==============================================');

// Test orbisigner authentication
function testOrbisignerAuth() {
  return new Promise((resolve, reject) => {
    const postData = JSON.stringify({
      email: 'trader@demo.orbitex.com',
      password: 'Trader123!@#$%^&*()'
    });

    const options = {
      hostname: 'localhost',
      port: 3330,
      path: '/api/v2/identity/sessions',
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Content-Length': Buffer.byteLength(postData)
      }
    };

    const req = http.request(options, (res) => {
      let data = '';
      res.on('data', (chunk) => {
        data += chunk;
      });
      res.on('end', () => {
        try {
          const response = JSON.parse(data);
          if (res.statusCode === 200 && response.email) {
            console.log('✅ Orbisigner Authentication: SUCCESS');
            console.log(`   User: ${response.email} (${response.uid})`);
            console.log(`   Role: ${response.role}, Level: ${response.level}`);
            console.log(`   State: ${response.state}`);
            resolve(response);
          } else {
            console.log('❌ Orbisigner Authentication: FAILED');
            console.log(`   Status: ${res.statusCode}`);
            console.log(`   Response: ${JSON.stringify(response, null, 2)}`);
            reject(new Error('Authentication failed'));
          }
        } catch (error) {
          console.log('❌ Orbisigner Authentication: ERROR');
          console.log(`   Parse error: ${error.message}`);
          console.log(`   Raw response: ${data}`);
          reject(error);
        }
      });
    });

    req.on('error', (error) => {
      console.log('❌ Orbisigner Authentication: CONNECTION ERROR');
      console.log(`   Error: ${error.message}`);
      reject(error);
    });

    req.write(postData);
    req.end();
  });
}

// Test frontend health
function testFrontendHealth() {
  return new Promise((resolve, reject) => {
    const options = {
      hostname: 'localhost',
      port: 3000,
      path: '/',
      method: 'GET'
    };

    const req = http.request(options, (res) => {
      if (res.statusCode === 200) {
        console.log('✅ Frontend Health: SUCCESS');
        console.log(`   Status: ${res.statusCode}`);
        resolve(true);
      } else {
        console.log('⚠️  Frontend Health: WARNING');
        console.log(`   Status: ${res.statusCode}`);
        resolve(false);
      }
    });

    req.on('error', (error) => {
      console.log('❌ Frontend Health: NOT RUNNING');
      console.log(`   Error: ${error.message}`);
      console.log('   Please start the frontend with: cd frontend && npm run dev');
      resolve(false);
    });

    req.setTimeout(5000, () => {
      console.log('❌ Frontend Health: TIMEOUT');
      req.destroy();
      resolve(false);
    });

    req.end();
  });
}

// Main test function
async function runTests() {
  try {
    console.log('\n1. Testing Orbisigner API...');
    await testOrbisignerAuth();
    
    console.log('\n2. Testing Frontend Health...');
    await testFrontendHealth();
    
    console.log('\n🎉 Authentication Setup Complete!');
    console.log('');
    console.log('Next Steps:');
    console.log('1. Start the frontend: cd frontend && npm run dev');
    console.log('2. Visit http://localhost:3000/auth/signin');
    console.log('3. Login with: trader@demo.orbitex.com / Trader123!@#$%^&*()');
    console.log('4. Verify that submenus appear after successful login');
    console.log('');
    console.log('Available Demo Accounts:');
    console.log('- trader@demo.orbitex.com / Trader123!@#$%^&*() ✅ WORKING');
    console.log('- admin@demo.orbitex.com / Admin123!@#$%^&*() ❌ (needs password fix)');
    console.log('- demo@orbitex.io / Demo123!@#$%^&*() ❌ (needs password fix)');
    
  } catch (error) {
    console.log('\n❌ Test Failed:', error.message);
    process.exit(1);
  }
}

runTests();
