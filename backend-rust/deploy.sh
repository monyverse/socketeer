#!/bin/bash

# Orbitex Backend Deployment Script
# Supports multiple cloud providers

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
PROJECT_NAME="orbitex-backend"
VERSION=$(git rev-parse --short HEAD)
REGION="us-central1"

# Function to print colored output
print_status() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to build the application
build_app() {
    print_status "Building Rust application..."
    
    # Check if we're in the right directory
    if [ ! -f "Cargo.toml" ]; then
        print_error "Cargo.toml not found. Please run this script from the backend-rust directory."
        exit 1
    fi
    
    # Build the application
    cargo build --release
    
    print_status "Build completed successfully!"
}

# Function to build Docker image
build_docker() {
    print_status "Building Docker image..."
    
    if ! command_exists docker; then
        print_error "Docker is not installed. Please install Docker first."
        exit 1
    fi
    
    docker build -t $PROJECT_NAME:$VERSION .
    docker tag $PROJECT_NAME:$VERSION $PROJECT_NAME:latest
    
    print_status "Docker image built successfully!"
}

# Function to deploy to Railway
deploy_railway() {
    print_status "Deploying to Railway..."
    
    if ! command_exists railway; then
        print_warning "Railway CLI not found. Installing..."
        npm install -g @railway/cli
    fi
    
    # Login to Railway if not already logged in
    if ! railway whoami >/dev/null 2>&1; then
        print_status "Please login to Railway..."
        railway login
    fi
    
    # Deploy the application
    railway up
    
    print_status "Deployment to Railway completed!"
}

# Function to deploy to DigitalOcean App Platform
deploy_digitalocean() {
    print_status "Deploying to DigitalOcean App Platform..."
    
    if ! command_exists doctl; then
        print_error "DigitalOcean CLI (doctl) not installed. Please install it first."
        exit 1
    fi
    
    # Check if doctl is authenticated
    if ! doctl account get >/dev/null 2>&1; then
        print_error "Please authenticate with DigitalOcean first: doctl auth init"
        exit 1
    fi
    
    # Deploy using the app.yaml configuration
    doctl apps create --spec .do/app.yaml
    
    print_status "Deployment to DigitalOcean completed!"
}

# Function to deploy to AWS ECS
deploy_aws() {
    print_status "Deploying to AWS ECS..."
    
    if ! command_exists aws; then
        print_error "AWS CLI not installed. Please install it first."
        exit 1
    fi
    
    # Check if AWS CLI is configured
    if ! aws sts get-caller-identity >/dev/null 2>&1; then
        print_error "AWS CLI not configured. Please run 'aws configure' first."
        exit 1
    fi
    
    # Get AWS account ID and region
    ACCOUNT_ID=$(aws sts get-caller-identity --query Account --output text)
    REGION=$(aws configure get region)
    
    # Build and push Docker image to ECR
    aws ecr get-login-password --region $REGION | docker login --username AWS --password-stdin $ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com
    
    docker tag $PROJECT_NAME:$VERSION $ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com/$PROJECT_NAME:$VERSION
    docker push $ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com/$PROJECT_NAME:$VERSION
    
    # Update ECS service
    aws ecs update-service --cluster orbitex-cluster --service orbitex-backend --force-new-deployment
    
    print_status "Deployment to AWS ECS completed!"
}

# Function to deploy to Google Cloud Run
deploy_gcp() {
    print_status "Deploying to Google Cloud Run..."
    
    if ! command_exists gcloud; then
        print_error "Google Cloud SDK not installed. Please install it first."
        exit 1
    fi
    
    # Check if gcloud is authenticated
    if ! gcloud auth list --filter=status:ACTIVE --format="value(account)" | grep -q .; then
        print_error "Please authenticate with Google Cloud first: gcloud auth login"
        exit 1
    fi
    
    # Set the project
    PROJECT_ID=$(gcloud config get-value project)
    if [ -z "$PROJECT_ID" ]; then
        print_error "No Google Cloud project set. Please set it with: gcloud config set project YOUR_PROJECT_ID"
        exit 1
    fi
    
    # Build and deploy using Cloud Build
    gcloud builds submit --config cloudbuild.yaml .
    
    print_status "Deployment to Google Cloud Run completed!"
}

# Function to deploy to Heroku
deploy_heroku() {
    print_status "Deploying to Heroku..."
    
    if ! command_exists heroku; then
        print_error "Heroku CLI not installed. Please install it first."
        exit 1
    fi
    
    # Check if Heroku app exists, create if not
    if ! heroku apps:info $PROJECT_NAME >/dev/null 2>&1; then
        print_status "Creating Heroku app..."
        heroku create $PROJECT_NAME
    fi
    
    # Deploy to Heroku
    heroku container:push web
    heroku container:release web
    
    print_status "Deployment to Heroku completed!"
}

# Function to run locally with Docker Compose
run_local() {
    print_status "Running locally with Docker Compose..."
    
    if ! command_exists docker-compose; then
        print_error "Docker Compose not installed. Please install it first."
        exit 1
    fi
    
    # Build and run the services
    docker-compose up --build -d
    
    print_status "Local deployment completed! Services are running."
    print_status "API Gateway: http://localhost:3000"
    print_status "Matching Engine: http://localhost:8080"
    print_status "Grafana: http://localhost:3001"
    print_status "Prometheus: http://localhost:9090"
}

# Main script
main() {
    print_status "Orbitex Backend Deployment Script"
    print_status "Version: $VERSION"
    
    # Parse command line arguments
    case "${1:-}" in
        "build")
            build_app
            ;;
        "docker")
            build_docker
            ;;
        "railway")
            build_app
            build_docker
            deploy_railway
            ;;
        "digitalocean"|"do")
            build_app
            build_docker
            deploy_digitalocean
            ;;
        "aws")
            build_app
            build_docker
            deploy_aws
            ;;
        "gcp"|"google")
            build_app
            build_docker
            deploy_gcp
            ;;
        "heroku")
            build_app
            build_docker
            deploy_heroku
            ;;
        "local")
            run_local
            ;;
        "all")
            build_app
            build_docker
            print_status "Deploying to all platforms..."
            deploy_railway &
            deploy_digitalocean &
            deploy_aws &
            deploy_gcp &
            wait
            print_status "All deployments completed!"
            ;;
        *)
            echo "Usage: $0 {build|docker|railway|digitalocean|aws|gcp|heroku|local|all}"
            echo ""
            echo "Commands:"
            echo "  build        - Build the Rust application"
            echo "  docker       - Build Docker image"
            echo "  railway      - Deploy to Railway"
            echo "  digitalocean - Deploy to DigitalOcean App Platform"
            echo "  aws          - Deploy to AWS ECS"
            echo "  gcp          - Deploy to Google Cloud Run"
            echo "  heroku       - Deploy to Heroku"
            echo "  local        - Run locally with Docker Compose"
            echo "  all          - Deploy to all platforms"
            exit 1
            ;;
    esac
}

# Run the main function
main "$@"
