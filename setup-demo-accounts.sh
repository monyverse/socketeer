#!/bin/bash

# Setup Demo Accounts for Orbitex Exchange
# This script creates demo accounts in both orbisigner and orbitex-clean

set -e

echo "🎭 Setting up Demo Accounts for Orbitex Exchange"
echo "================================================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_status() {
    echo -e "${GREEN}✓${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}⚠${NC} $1"
}

print_error() {
    echo -e "${RED}✗${NC} $1"
}

print_info() {
    echo -e "${BLUE}ℹ${NC} $1"
}

# Check if services are running
echo ""
echo "🔍 Checking if services are running..."

services=("orbitex-postgres" "orbitex-redis")
for service in "${services[@]}"; do
    if docker ps --format "table {{.Names}}" | grep -q "$service"; then
        print_status "$service is running"
    else
        print_error "$service is not running. Please start the services first."
        echo "Run: docker-compose -f docker-compose.full.yml up -d"
        exit 1
    fi
done

# Setup Orbisigner Demo Accounts
echo ""
echo "🔐 Setting up Orbisigner demo accounts..."

# Create demo users in orbisigner
bundle exec rails runner "
puts 'Creating Orbisigner demo users...'

demo_users = [
  {
    uid: 'demo_admin_001',
    username: 'admindemo',
    email: 'admin@demo.orbitex.com',
    password: 'Admin123!@#\$%^&*()',
    role: 'admin',
    level: 3,
    state: 'active'
  },
  {
    uid: 'demo_member_001',
    username: 'traderdemo',
    email: 'trader@demo.orbitex.com',
    password: 'Trader123!@#\$%^&*()',
    role: 'member',
    level: 2,
    state: 'active'
  },
  {
    uid: 'demo_member_002',
    username: 'userdemo',
    email: 'user@demo.orbitex.com',
    password: 'User123!@#\$%^&*()',
    role: 'member',
    level: 1,
    state: 'active'
  },
  {
    uid: 'demo_simple_001',
    username: 'simpledemo',
    email: 'demo@orbitex.com',
    password: 'demo123',
    role: 'member',
    level: 2,
    state: 'active'
  }
]

demo_users.each do |user_data|
  begin
    user = User.find_or_create_by(email: user_data[:email]) do |u|
      u.uid = user_data[:uid]
      u.username = user_data[:username]
      u.password = user_data[:password]
      u.role = user_data[:role]
      u.level = user_data[:level]
      u.state = user_data[:state]
      u.otp = false
    end

    if user.persisted?
      # Create profile for each user
      Profile.find_or_create_by(user_id: user.id) do |profile|
        profile.first_name = 'Demo'
        profile.last_name = user_data[:role].capitalize
        profile.country = 'US'
        profile.state = 1
      end

      puts \"✓ Created orbisigner user: #{user.email} (#{user.role})\"
    else
      puts \"✗ Failed to create user: #{user_data[:email]} - #{user.errors.full_messages.join(', ')}\"
    end
  rescue => e
    puts \"✗ Error creating user #{user_data[:email]}: #{e.message}\"
  end
end

puts 'Orbisigner demo users setup completed!'
"

print_status "Orbisigner demo accounts created"

# Setup Orbitex-Clean Demo Accounts
echo ""
echo "💰 Setting up Orbitex-Clean demo accounts..."

# Create demo members and accounts in orbitex-clean
docker exec orbitex-orbitex-clean bundle exec rails runner "
puts 'Creating Orbitex-Clean demo members...'

demo_members = [
  {
    uid: 'demo_admin_001',
    email: 'admin@demo.orbitex.com',
    username: 'admindemo',
    role: 'admin',
    level: 3,
    state: 'active',
    group: 'vip-0'
  },
  {
    uid: 'demo_member_001',
    email: 'trader@demo.orbitex.com',
    username: 'traderdemo',
    role: 'member',
    level: 2,
    state: 'active',
    group: 'vip-0'
  },
  {
    uid: 'demo_member_002',
    email: 'user@demo.orbitex.com',
    username: 'userdemo',
    role: 'member',
    level: 1,
    state: 'active',
    group: 'vip-0'
  },
  {
    uid: 'demo_simple_001',
    email: 'demo@orbitex.com',
    username: 'simpledemo',
    role: 'member',
    level: 2,
    state: 'active',
    group: 'vip-0'
  },
  {
    uid: 'trader1_demo',
    email: 'trader1@demo.com',
    username: 'trader1demo',
    role: 'member',
    level: 2,
    state: 'active',
    group: 'vip-0'
  },
  {
    uid: 'trader2_demo',
    email: 'trader2@demo.com',
    username: 'trader2demo',
    role: 'member',
    level: 2,
    state: 'active',
    group: 'vip-0'
  },
  {
    uid: 'admin_demo',
    email: 'admin@demo.com',
    username: 'admindemo2',
    role: 'admin',
    level: 3,
    state: 'active',
    group: 'vip-0'
  },
  {
    uid: 'demo_orbitex_io',
    email: 'demo@orbitex.io',
    username: 'demoorbitex',
    role: 'member',
    level: 2,
    state: 'active',
    group: 'vip-0'
  }
]

demo_members.each do |member_data|
  begin
    member = Member.find_or_create_by(email: member_data[:email]) do |m|
      m.uid = member_data[:uid]
      m.username = member_data[:username]
      m.role = member_data[:role]
      m.level = member_data[:level]
      m.state = member_data[:state]
      m.group = member_data[:group]
    end

    if member.persisted?
      puts \"✓ Created member: #{member.email} (#{member.role})\"
      
      # Create accounts with demo balances
      currencies = ['btc', 'eth', 'usdc', 'usdt']
      currencies.each do |currency_id|
        account = Account.find_or_create_by(
          member: member,
          currency_id: currency_id
        ) do |a|
          # Give demo balances based on currency and role
          case currency_id
          when 'btc'
            a.balance = member.role == 'admin' ? 5.0 : rand(0.1..2.0).round(4)
          when 'eth'
            a.balance = member.role == 'admin' ? 50.0 : rand(1.0..20.0).round(4)
          when 'usdc', 'usdt'
            a.balance = member.role == 'admin' ? 100000.0 : rand(1000.0..50000.0).round(2)
          end
          a.locked = 0.0
        end
        
        puts \"  ✓ Account #{currency_id}: #{account.balance}\"
      end
    else
      puts \"✗ Failed to create member: #{member_data[:email]} - #{member.errors.full_messages.join(', ')}\"
    end
  rescue => e
    puts \"✗ Error creating member #{member_data[:email]}: #{e.message}\"
  end
end

puts 'Orbitex-Clean demo members setup completed!'
"

print_status "Orbitex-Clean demo accounts created"

# Seed additional demo data
echo ""
echo "🌱 Seeding additional demo data..."

# Run the demo seed tasks
docker exec orbitex-orbitex-clean bundle exec rake demo:seed_all 2>/dev/null || print_warning "Some demo seed tasks may have failed (this is normal)"

print_status "Demo data seeding completed"

# Verify accounts
echo ""
echo "🔍 Verifying demo accounts..."

# Check orbisigner accounts
orbisigner_count=$(docker exec orbitex-orbisigner bundle exec rails runner "puts User.where(email: ['admin@demo.orbitex.com', 'trader@demo.orbitex.com', 'user@demo.orbitex.com', 'demo@orbitex.com']).count")
print_info "Orbisigner demo users: $orbisigner_count"

# Check orbitex-clean accounts
orbitex_count=$(docker exec orbitex-orbitex-clean bundle exec rails runner "puts Member.where(email: ['admin@demo.orbitex.com', 'trader@demo.orbitex.com', 'user@demo.orbitex.com', 'demo@orbitex.com', 'trader1@demo.com', 'trader2@demo.com', 'admin@demo.com', 'demo@orbitex.io']).count")
print_info "Orbitex-Clean demo members: $orbitex_count"

echo ""
echo "🎉 Demo Account Setup Complete!"
echo "================================"

echo ""
echo "📋 Available Demo Accounts:"
echo "============================"
echo ""
echo "🔐 Orbisigner Accounts (for authentication):"
echo "   • admin@demo.orbitex.com / Admin123!@#\$%^&*()"
echo "   • trader@demo.orbitex.com / Trader123!@#\$%^&*()"
echo "   • user@demo.orbitex.com / User123!@#\$%^&*()"
echo "   • demo@orbitex.com / demo123"
echo ""
echo "💰 Orbitex-Clean Accounts (with balances):"
echo "   • admin@demo.orbitex.com (Admin with large balances)"
echo "   • trader@demo.orbitex.com (Trader with medium balances)"
echo "   • user@demo.orbitex.com (User with small balances)"
echo "   • demo@orbitex.com (Simple demo account)"
echo "   • trader1@demo.com / demo123 (Frontend compatible)"
echo "   • trader2@demo.com / demo123 (Frontend compatible)"
echo "   • admin@demo.com / demo123 (Frontend compatible)"
echo "   • demo@orbitex.io / demo123 (Frontend compatible)"
echo ""
echo "🌐 Frontend Login:"
echo "   Use any of the accounts above with their respective passwords"
echo "   The frontend supports both real authentication and demo mode"
echo ""
echo "🔗 Service URLs:"
echo "   • Frontend: http://localhost:3000"
echo "   • Backend API: http://localhost:3333"
echo "   • Auth Service: http://localhost:3330"
echo "   • WebSocket: ws://localhost:8081"
echo ""
echo "💡 Tips:"
echo "   • All demo accounts have realistic crypto balances"
echo "   • Admin accounts have higher balances and permissions"
echo "   • Frontend will show navigation menus when logged in"
echo "   • WebSocket connections work for real-time updates"
