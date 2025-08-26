#!/bin/bash

# Exit on any error
set -e

echo "🚀 Setting up orbitex-old for Ruby 3.3.9..."

# Check if Ruby 3.3.9 is installed
if ! ruby -v | grep -q "3.3.9"; then
    echo "❌ Ruby 3.3.9 is required. Please install it first."
    echo "   You can use rbenv: rbenv install 3.3.9 && rbenv local 3.3.9"
    echo "   Or rvm: rvm install 3.3.9 && rvm use 3.3.9"
    exit 1
fi

echo "✅ Ruby version: $(ruby -v)"

# Install bundler
echo "📦 Installing bundler..."
gem install bundler:2.4.22

# Install gems
echo "📦 Installing gems..."
bundle install

# Copy environment file if it doesn't exist
if [ ! -f .env ]; then
    echo "📝 Creating .env file from example..."
    cp .env.example .env 2>/dev/null || echo "⚠️  No .env.example found, you'll need to create .env manually"
fi

# Setup database
echo "🗄️  Setting up database..."
bundle exec rake db:create
bundle exec rake db:migrate
bundle exec rake db:seed

echo "✅ Setup complete! You can now run:"
echo "   bundle exec rails server"
echo "   or"
echo "   bundle exec puma --config config/puma.rb"
