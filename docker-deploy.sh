#!/bin/bash

# Docker Deployment Script for Orbitex Exchange
# This script builds and deploys all services using Docker Compose

set -e

echo "🚀 Orbitex Exchange Docker Deployment Script"
echo "============================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Docker and Docker Compose are installed
check_dependencies() {
    print_status "Checking dependencies..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker is not installed. Please install Docker first."
        exit 1
    fi
    
    if ! docker compose version &> /dev/null; then
        print_error "Docker Compose is not installed. Please install Docker Compose first."
        exit 1
    fi
    
    print_success "Dependencies check passed"
}

# Stop and remove existing containers
cleanup() {
    print_status "Cleaning up existing containers..."
    docker compose -f docker-compose.full.yml down --remove-orphans || true
    docker system prune -f || true
    print_success "Cleanup completed"
}

# Build Docker images
build_images() {
    print_status "Building Docker images..."
    
    # Build Orbisigner
    print_status "Building Orbisigner image..."
    docker compose -f docker-compose.full.yml build orbisigner
    
    # Build Orbitex-Clean
    print_status "Building Orbitex-Clean image..."
    docker compose -f docker-compose.full.yml build orbitex-clean
    
    # Build Socketeer
    print_status "Building Socketeer image..."
    docker compose -f docker-compose.full.yml build socketeer
    
    # Build Frontend
    print_status "Building Frontend image..."
    docker compose -f docker-compose.full.yml build frontend
    
    # Build Admin Dashboard
    print_status "Building Admin Dashboard image..."
    docker compose -f docker-compose.full.yml build admin-dashboard
    
    print_success "All images built successfully"
}

# Start services
start_services() {
    print_status "Starting services..."
    
    # Start infrastructure services first
    print_status "Starting infrastructure services (PostgreSQL, Redis, InfluxDB)..."
    docker compose -f docker-compose.full.yml up -d postgres redis influxdb
    
    # Wait for infrastructure to be ready
    print_status "Waiting for infrastructure services to be ready..."
    sleep 30
    
    # Start Orbisigner
    print_status "Starting Orbisigner auth service..."
    docker compose -f docker-compose.full.yml up -d orbisigner
    
    # Wait for Orbisigner to be ready
    print_status "Waiting for Orbisigner to be ready..."
    sleep 30
    
    # Start Orbitex-Clean
    print_status "Starting Orbitex-Clean backend..."
    docker compose -f docker-compose.full.yml up -d orbitex-clean
    
    # Wait for Orbitex-Clean to be ready
    print_status "Waiting for Orbitex-Clean to be ready..."
    sleep 30
    
    # Start Socketeer
    print_status "Starting Socketeer WebSocket service..."
    docker compose -f docker-compose.full.yml up -d socketeer
    
    # Wait for Socketeer to be ready
    print_status "Waiting for Socketeer to be ready..."
    sleep 30
    
    # Start Frontend
    print_status "Starting Frontend application..."
    docker compose -f docker-compose.full.yml up -d frontend
    
    # Start Admin Dashboard
    print_status "Starting Admin Dashboard..."
    docker compose -f docker-compose.full.yml up -d admin-dashboard
    
    print_success "All services started successfully"
}

# Check service health
check_health() {
    print_status "Checking service health..."
    
    # Check PostgreSQL
    if docker compose -f docker-compose.full.yml exec -T postgres pg_isready -U postgres; then
        print_success "PostgreSQL is healthy"
    else
        print_error "PostgreSQL is not healthy"
    fi
    
    # Check Redis
    if docker compose -f docker-compose.full.yml exec -T redis redis-cli ping | grep -q PONG; then
        print_success "Redis is healthy"
    else
        print_error "Redis is not healthy"
    fi
    
    # Check Orbisigner
    if curl -f http://localhost:3330/health &> /dev/null; then
        print_success "Orbisigner is healthy"
    else
        print_warning "Orbisigner health check failed (may still be starting)"
    fi
    
    # Check Orbitex-Clean
    if curl -f http://localhost:3333/health &> /dev/null; then
        print_success "Orbitex-Clean is healthy"
    else
        print_warning "Orbitex-Clean health check failed (may still be starting)"
    fi
    
    # Check Socketeer
    if curl -f http://localhost:4242/metrics &> /dev/null; then
        print_success "Socketeer is healthy"
    else
        print_warning "Socketeer health check failed (may still be starting)"
    fi
    
    # Check Frontend
    if curl -f http://localhost:3000 &> /dev/null; then
        print_success "Frontend is healthy"
    else
        print_warning "Frontend health check failed (may still be starting)"
    fi
    
    # Check Admin Dashboard
    if curl -f http://localhost:3001 &> /dev/null; then
        print_success "Admin Dashboard is healthy"
    else
        print_warning "Admin Dashboard health check failed (may still be starting)"
    fi
}

# Setup databases
setup_databases() {
    print_status "Setting up databases..."
    
    # Wait for services to be fully ready
    sleep 60
    
    # Create Orbisigner database
    print_status "Creating Orbisigner database..."
    docker compose -f docker-compose.yml exec -T postgres createdb -U postgres orbisigner_development || print_warning "Orbisigner database may already exist"
    
    # Run Orbisigner migrations
    print_status "Running Orbisigner migrations..."
    docker compose -f docker-compose.yml exec -T orbisigner bundle exec rails db:migrate || print_warning "Orbisigner migrations may have failed"
    
    # Seed Orbisigner admin user
    print_status "Seeding Orbisigner admin user..."
    docker compose -f docker-compose.yml exec -T orbisigner bundle exec rails db:seed || print_warning "Orbisigner seeding may have failed"
    
    # Run Orbitex-Clean migrations
    print_status "Running Orbitex-Clean migrations..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails db:migrate || print_warning "Orbitex-Clean migrations may have failed"
    
    # Seed Orbitex-Clean demo data
    print_status "Seeding Orbitex-Clean demo data..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails runner /home/app/final_seed.rb || print_warning "Orbitex-Clean seeding may have failed"
    
    print_success "Database setup completed"
}

# Show service URLs
show_urls() {
    print_success "Deployment completed! Services are available at:"
    echo ""
    echo "🌐 Frontend:           http://localhost:3000"
    echo "📊 Admin Dashboard:    http://localhost:3001"
    echo "🔐 Orbisigner Auth:    http://localhost:3330"
    echo "⚡ Orbitex-Clean API:  http://localhost:3333"
    echo "🗄️  PostgreSQL:        localhost:5432"
    echo "🔴 Redis:             localhost:6379"
    echo "📊 InfluxDB:          http://localhost:8086"
    echo "🐰 RabbitMQ:          localhost:5672 (AMQP)"
    echo "🌐 Socketeer WS:      ws://localhost:8081"
    echo ""
    echo "📋 Health Checks:"
    echo "   - Frontend:        http://localhost:3000"
    echo "   - Admin Dashboard: http://localhost:3001"
    echo "   - Orbisigner:      http://localhost:3330/health"
    echo "   - Orbitex-Clean:   http://localhost:3333/health"
    echo "   - InfluxDB:        http://localhost:8086/health"
    echo "   - RabbitMQ:        http://localhost:15672 (Management UI)"
    echo "   - Socketeer:       http://localhost:4242/metrics"
    echo ""
    echo "🔑 Demo Account Credentials:"
    echo "   - Admin:           admin@demo.orbitex.com / Admin123!@#\$%^&*()"
    echo "   - Trader:          trader@demo.orbitex.com / Trader123!@#\$%^&*()"
    echo "   - User:            user@demo.orbitex.com / User123!@#\$%^&*()"
    echo "   - PostgreSQL:      postgres/password"
    echo "   - InfluxDB:        admin/password123"
    echo "   - RabbitMQ:        orbitex/orbitex123"
    echo ""
    echo "📊 To view logs: docker compose -f docker-compose.full.yml logs -f [service_name]"
    echo "🛑 To stop all:  docker compose -f docker-compose.full.yml down"
}

# Main deployment function
main() {
    case "${1:-deploy}" in
        "deploy")
            check_dependencies
            cleanup
            build_images
            start_services
            setup_databases
            check_health
            show_urls
            ;;
        "build")
            check_dependencies
            build_images
            ;;
        "start")
            start_services
            ;;
        "stop")
            docker compose -f docker-compose.full.yml down
            ;;
        "restart")
            docker compose -f docker-compose.full.yml restart
            ;;
        "logs")
            docker compose -f docker-compose.full.yml logs -f "${2:-}"
            ;;
        "health")
            check_health
            ;;
        "clean")
            cleanup
            ;;
        *)
            echo "Usage: $0 {deploy|build|start|stop|restart|logs|health|clean}"
            echo ""
            echo "Commands:"
            echo "  deploy   - Full deployment (build, start, setup)"
            echo "  build    - Build Docker images only"
            echo "  start    - Start services only"
            echo "  stop     - Stop all services"
            echo "  restart  - Restart all services"
            echo "  logs     - Show logs (optionally specify service name)"
            echo "  health   - Check service health"
            echo "  clean    - Clean up containers and images"
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"
