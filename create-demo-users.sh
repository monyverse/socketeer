#!/bin/bash

# Demo Users Creation Script for Orbitex Exchange
# This script creates demo users for testing the system

AUTH_SERVICE_URL="https://orbitex-auth-service-976099405307.us-central1.run.app"

echo "🚀 Creating demo users for Orbitex Exchange..."

# Demo users data - using parallel arrays
emails=(
    "user@orbitex.com"
    "superadmin@orbitex.com"
    "compliance@orbitex.com"
    "support@orbitex.com"
    "operator@orbitex.com"
    "kevinmaexx@gmail.com"
)

passwords=(
    "DemoUser123!"
    "SuperAdmin123!"
    "Compliance123!"
    "Support123!"
    "Operator123!"
    "cSMn2HjAt7HajYA@"
)

# Create each demo user
for i in "${!emails[@]}"; do
    email="${emails[$i]}"
    password="${passwords[$i]}"
    
    echo "📝 Creating user: $email"
    
    # Register the user
    response=$(curl -s -X POST "$AUTH_SERVICE_URL/auth/register" \
        -H "Content-Type: application/json" \
        -d "{
            \"email\": \"$email\",
            \"password\": \"$password\",
            \"first_name\": \"Demo\",
            \"last_name\": \"User\",
            \"phone\": \"+1234567890\",
            \"terms_accepted\": true
        }")
    
    if echo "$response" | grep -q "success.*true"; then
        echo "✅ Successfully created user: $email"
    else
        echo "⚠️  User might already exist or error occurred: $email"
        echo "Response: $response"
    fi
    
    echo "---"
done

echo "🎉 Demo users creation completed!"
echo ""
echo "📋 Demo Users Summary:"
echo "======================"
echo "1. Frontend User: user@orbitex.com / DemoUser123!"
echo "2. Super Admin: superadmin@orbitex.com / SuperAdmin123!"
echo "3. Compliance Officer: compliance@orbitex.com / Compliance123!"
echo "4. Support Agent: support@orbitex.com / Support123!"
echo "5. Trading Operator: operator@orbitex.com / Operator123!"
echo "6. Kevin Mae: kevinmaexx@gmail.com / cSMn2HjAt7HajYA@"
echo ""
echo "🔗 Frontend URL: https://orbitex-frontend.vercel.app/"
echo "🔗 Admin Dashboard: https://orbitex-admin-dashboard.vercel.app/"
echo "🔗 Auth Service: $AUTH_SERVICE_URL"
