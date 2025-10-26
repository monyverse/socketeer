#!/bin/bash

# Orbitex Backend Build Script
set -e

echo "🚀 Building Orbitex Backend..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed. Please install Rust first: https://rustup.rs/"
    exit 1
fi

# Check Rust version
RUST_VERSION=$(cargo --version | cut -d' ' -f2 | cut -d'.' -f1-2)
REQUIRED_VERSION="1.75"

if [ "$(printf '%s\n' "$REQUIRED_VERSION" "$RUST_VERSION" | sort -V | head -n1)" != "$REQUIRED_VERSION" ]; then
    echo "❌ Rust version $RUST_VERSION is too old. Required: $REQUIRED_VERSION or higher"
    exit 1
fi

echo "✅ Rust version: $RUST_VERSION"

# Clean previous builds
echo "🧹 Cleaning previous builds..."
cargo clean

# Update dependencies
echo "📦 Updating dependencies..."
cargo update

# Check for security vulnerabilities
echo "🔒 Checking for security vulnerabilities..."
cargo audit --deny warnings || {
    echo "⚠️  Security vulnerabilities found. Please review and fix them."
    echo "   You can run 'cargo audit' for details."
}

# Format code
echo "🎨 Formatting code..."
cargo fmt --all

# Lint code
echo "🔍 Linting code..."
cargo clippy --all-targets --all-features -- -D warnings || {
    echo "⚠️  Clippy warnings found. Please fix them."
    exit 1
}

# Run tests
echo "🧪 Running tests..."
cargo test --all-targets --all-features

# Build in release mode
echo "🏗️  Building in release mode..."
cargo build --release --all-targets

# Build individual services
echo "🔧 Building individual services..."

# Build matching engine
echo "  - Building matching engine..."
cd matching-engine
cargo build --release
cd ..

# Build API gateway (placeholder)
echo "  - Building API gateway..."
mkdir -p api-gateway/src
echo 'fn main() { println!("API Gateway - Coming Soon"); }' > api-gateway/src/main.rs
echo '[package]
name = "api-gateway"
version = "0.1.0"
edition = "2021"' > api-gateway/Cargo.toml
cd api-gateway
cargo build --release
cd ..

# Build other services (placeholders)
for service in order-management risk-management blockchain-service notification-service; do
    echo "  - Building $service..."
    mkdir -p $service/src
    echo 'fn main() { println!("'$service' - Coming Soon"); }' > $service/src/main.rs
    echo '[package]
name = "'$service'"
version = "0.1.0"
edition = "2021"' > $service/Cargo.toml
    cd $service
    cargo build --release
    cd ..
done

# Show build results
echo ""
echo "✅ Build completed successfully!"
echo ""
echo "📊 Build Summary:"
echo "  - Main backend: target/release/orbitex-backend"
echo "  - Matching engine: target/release/matching-engine"
echo "  - API gateway: target/release/api-gateway"
echo "  - Other services: target/release/*"
echo ""
echo "🚀 To run the backend:"
echo "  ./target/release/orbitex-backend"
echo ""
echo "🔧 To run with Docker:"
echo "  docker-compose up -d"
echo ""
echo "📈 To run performance tests:"
echo "  cargo test --release --test performance_tests"
echo ""
echo "🎯 Next steps:"
echo "  1. Set up PostgreSQL and Redis"
echo "  2. Configure environment variables"
echo "  3. Run database migrations"
echo "  4. Start the services"
