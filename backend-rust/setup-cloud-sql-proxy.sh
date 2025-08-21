#!/bin/bash

# Cloud SQL Proxy Setup Script for Orbitex Backend
# This script sets up Cloud SQL Proxy for secure database connections

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
INSTANCE_NAME="orbitex-auth-db"
DATABASE_NAME="orbitex_auth_db"
DATABASE_USER="postgres"
DATABASE_PASSWORD="orteTeb23@4r"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔧 Setting up Cloud SQL Proxy for Orbitex Backend${NC}"
echo -e "${BLUE}================================================${NC}"

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check prerequisites
echo -e "${YELLOW}📋 Checking prerequisites...${NC}"

if ! command_exists gcloud; then
    echo -e "${RED}❌ Google Cloud CLI (gcloud) is not installed.${NC}"
    echo "Please install it from: https://cloud.google.com/sdk/docs/install"
    exit 1
fi

echo -e "${GREEN}✅ Prerequisites check passed${NC}"

# Authenticate with Google Cloud
echo -e "${YELLOW}🔐 Authenticating with Google Cloud...${NC}"
gcloud auth login --no-launch-browser

# Set project
echo -e "${YELLOW}🏗️  Setting Google Cloud project...${NC}"
gcloud config set project $PROJECT_ID

# Enable required APIs
echo -e "${YELLOW}🔧 Enabling required Google Cloud APIs...${NC}"
gcloud services enable sqladmin.googleapis.com
gcloud services enable cloudresourcemanager.googleapis.com

# Check if Cloud SQL instance exists
echo -e "${YELLOW}🔍 Checking Cloud SQL instance...${NC}"
if gcloud sql instances describe $INSTANCE_NAME --quiet 2>/dev/null; then
    echo -e "${GREEN}✅ Cloud SQL instance '$INSTANCE_NAME' exists${NC}"
else
    echo -e "${YELLOW}⚠️  Cloud SQL instance '$INSTANCE_NAME' does not exist. Creating...${NC}"
    
    # Create Cloud SQL instance
    gcloud sql instances create $INSTANCE_NAME \
        --database-version=POSTGRES_17 \
        --tier=db-perf-optimized-N-4 \
        --region=$REGION \
        --storage-type=SSD \
        --storage-size=10GB \
        --backup-start-time="02:00" \
        --maintenance-window-day=SUN \
        --maintenance-window-hour=02 \
        --availability-type=zonal \
        --storage-auto-increase \
        --require-ssl
    
    echo -e "${GREEN}✅ Cloud SQL instance created successfully${NC}"
fi

# Set database password
echo -e "${YELLOW}🔐 Setting database password...${NC}"
gcloud sql users set-password $DATABASE_USER \
    --instance=$INSTANCE_NAME \
    --password="$DATABASE_PASSWORD"

# Create database if it doesn't exist
echo -e "${YELLOW}🗄️  Creating database if it doesn't exist...${NC}"
gcloud sql databases create $DATABASE_NAME \
    --instance=$INSTANCE_NAME \
    --quiet || echo -e "${YELLOW}⚠️  Database might already exist${NC}"

# Get the connection name
CONNECTION_NAME=$(gcloud sql instances describe $INSTANCE_NAME --format='value(connectionName)')
echo -e "${GREEN}✅ Connection name: $CONNECTION_NAME${NC}"

# Create service account for Cloud SQL Proxy
echo -e "${YELLOW}👤 Creating service account for Cloud SQL Proxy...${NC}"
SERVICE_ACCOUNT_NAME="cloud-sql-proxy-sa"
SERVICE_ACCOUNT_EMAIL="$SERVICE_ACCOUNT_NAME@$PROJECT_ID.iam.gserviceaccount.com"

# Check if service account exists
if gcloud iam service-accounts describe $SERVICE_ACCOUNT_EMAIL --quiet 2>/dev/null; then
    echo -e "${GREEN}✅ Service account already exists${NC}"
else
    gcloud iam service-accounts create $SERVICE_ACCOUNT_NAME \
        --display-name="Cloud SQL Proxy Service Account"
    echo -e "${GREEN}✅ Service account created successfully${NC}"
fi

# Grant necessary permissions
echo -e "${YELLOW}🔑 Granting Cloud SQL Client role...${NC}"
gcloud projects add-iam-policy-binding $PROJECT_ID \
    --member="serviceAccount:$SERVICE_ACCOUNT_EMAIL" \
    --role="roles/cloudsql.client"

# Create and download service account key
echo -e "${YELLOW}🔑 Creating service account key...${NC}"
KEY_FILE="cloud-sql-proxy-key.json"
gcloud iam service-accounts keys create $KEY_FILE \
    --iam-account=$SERVICE_ACCOUNT_EMAIL

echo -e "${GREEN}✅ Service account key created: $KEY_FILE${NC}"

# Update the deployment script with Cloud SQL Proxy configuration
echo -e "${YELLOW}📝 Updating deployment configuration...${NC}"

# Create updated deployment script
cat > cloud-build-deploy-with-proxy.sh << EOF
#!/bin/bash

# Google Cloud Build Deployment Script for Orbitex Backend with Cloud SQL Proxy
# This script uses Cloud Build and Cloud SQL Proxy for secure database connections

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
SERVICE_NAME="orbitex-backend"
IMAGE_NAME="gcr.io/\$PROJECT_ID/\$SERVICE_NAME"
VERSION=\$(date +%Y%m%d-%H%M%S)
INSTANCE_NAME="orbitex-auth-db"
CONNECTION_NAME="\$PROJECT_ID:\$REGION:\$INSTANCE_NAME"

# Colors for output
RED='\\033[0;31m'
GREEN='\\033[0;32m'
YELLOW='\\033[1;33m'
BLUE='\\033[0;34m'
NC='\\033[0m' # No Color

echo -e "\${BLUE}🚀 Starting Google Cloud Build Deployment with Cloud SQL Proxy${NC}"
echo -e "\${BLUE}========================================================${NC}"

# Function to check if command exists
command_exists() {
    command -v "\$1" >/dev/null 2>&1
}

# Check prerequisites
echo -e "\${YELLOW}📋 Checking prerequisites...${NC}"

if ! command_exists gcloud; then
    echo -e "\${RED}❌ Google Cloud CLI (gcloud) is not installed.${NC}"
    echo "Please install it from: https://cloud.google.com/sdk/docs/install"
    exit 1
fi

echo -e "\${GREEN}✅ Prerequisites check passed${NC}"

# Authenticate with Google Cloud
echo -e "\${YELLOW}🔐 Authenticating with Google Cloud...${NC}"
gcloud auth login --no-launch-browser

# Set project
echo -e "\${YELLOW}🏗️  Setting Google Cloud project...${NC}"
gcloud config set project \$PROJECT_ID

# Set region for Cloud Run
echo -e "\${YELLOW}🌍 Setting Cloud Run region...${NC}"
gcloud config set run/region \$REGION

# Enable required APIs
echo -e "\${YELLOW}🔧 Enabling required Google Cloud APIs...${NC}"
gcloud services enable cloudbuild.googleapis.com
gcloud services enable run.googleapis.com
gcloud services enable containerregistry.googleapis.com
gcloud services enable sqladmin.googleapis.com
gcloud services enable redis.googleapis.com

# Build and push using Cloud Build
echo -e "\${YELLOW}🔨 Building and pushing with Cloud Build...${NC}"
gcloud builds submit --tag \$IMAGE_NAME:\$VERSION .

# Tag as latest
echo -e "\${YELLOW}🏷️  Tagging as latest...${NC}"
gcloud container images add-tag \$IMAGE_NAME:\$VERSION \$IMAGE_NAME:latest --quiet

# Deploy to Cloud Run with Cloud SQL Proxy
echo -e "\${YELLOW}🚀 Deploying to Google Cloud Run with Cloud SQL Proxy...${NC}"
echo -e "\${BLUE}📊 Deployment Configuration:${NC}"
echo "  Service Name: \$SERVICE_NAME"
echo "  Image: \$IMAGE_NAME:\$VERSION"
echo "  Region: \$REGION"
echo "  Project: \$PROJECT_ID"
echo "  Cloud SQL Connection: \$CONNECTION_NAME"

gcloud run deploy "\$SERVICE_NAME" \\
    --image "\$IMAGE_NAME:\$VERSION" \\
    --platform managed \\
    --region "\$REGION" \\
    --allow-unauthenticated \\
    --memory 2Gi \\
    --cpu 2 \\
    --max-instances 10 \\
    --min-instances 1 \\
    --add-cloudsql-instances "\$CONNECTION_NAME" \\
    --set-env-vars "DATABASE_URL=postgresql://postgres:orteTCF23r@localhost:5432/orbitex_auth_db" \\
    --set-env-vars "REDIS_URL=redis://10.8.45.99:6379" \\
    --set-env-vars "JWT_SECRET=0ca368b9adc2aad05d3834f5aead1a647a3646cb34b7e05050890d0dc1b7da37" \\
    --set-env-vars "AUTH_SERVICE_URL=https://orbitex-auth-service-976099405307.us-central1.run.app"

# Get the service URL
SERVICE_URL=\$(gcloud run services describe \$SERVICE_NAME --region=\$REGION --format='value(status.url)')

echo -e "\${GREEN}✅ Deployment completed successfully!${NC}"
echo -e "\${GREEN}🌐 Service URL: \$SERVICE_URL${NC}"
echo -e "\${GREEN}📊 View logs: gcloud logs tail --service=\$SERVICE_NAME --region=\$REGION${NC}"

# Test the deployment
echo -e "\${YELLOW}🧪 Testing deployment...${NC}"
sleep 10

if curl -f -s "\$SERVICE_URL/health" > /dev/null; then
    echo -e "\${GREEN}✅ Health check passed!${NC}"
else
    echo -e "\${RED}❌ Health check failed!${NC}"
    echo "Check the logs: gcloud logs tail --service=\$SERVICE_NAME --region=\$REGION"
fi

echo -e "\${BLUE}🎉 Google Cloud Build deployment with Cloud SQL Proxy completed!${NC}"
echo -e "\${BLUE}Service is available at: \$SERVICE_URL${NC}"
EOF

chmod +x cloud-build-deploy-with-proxy.sh

echo -e "${GREEN}✅ Updated deployment script created: cloud-build-deploy-with-proxy.sh${NC}"

# Create a test script for Cloud SQL Proxy
cat > test-cloud-sql-connection.sh << EOF
#!/bin/bash

# Test Cloud SQL Connection Script
# This script tests the connection to Cloud SQL using the proxy

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
INSTANCE_NAME="orbitex-auth-db"
CONNECTION_NAME="\$PROJECT_ID:\$REGION:\$INSTANCE_NAME"
DATABASE_NAME="orbitex_auth_db"
DATABASE_USER="postgres"
DATABASE_PASSWORD="orteTeb23@4r"

# Colors for output
RED='\\033[0;31m'
GREEN='\\033[0;32m'
YELLOW='\\033[1;33m'
BLUE='\\033[0;34m'
NC='\\033[0m' # No Color

echo -e "\${BLUE}🧪 Testing Cloud SQL Connection${NC}"
echo -e "\${BLUE}============================${NC}"

# Check if cloud-sql-proxy is installed
if ! command -v cloud-sql-proxy >/dev/null 2>&1; then
    echo -e "\${YELLOW}📥 Installing Cloud SQL Proxy...${NC}"
    
    # Download Cloud SQL Proxy
    curl -o cloud-sql-proxy https://storage.googleapis.com/cloud-sql-connectors/cloud-sql-proxy/v2.8.1/cloud-sql-proxy.linux.amd64
    chmod +x cloud-sql-proxy
    sudo mv cloud-sql-proxy /usr/local/bin/
    
    echo -e "\${GREEN}✅ Cloud SQL Proxy installed${NC}"
fi

# Start Cloud SQL Proxy in background
echo -e "\${YELLOW}🔌 Starting Cloud SQL Proxy...${NC}"
cloud-sql-proxy --instances=\$CONNECTION_NAME --credentials-file=cloud-sql-proxy-key.json &
PROXY_PID=\$!

# Wait for proxy to start
sleep 5

# Test connection
echo -e "\${YELLOW}🔍 Testing database connection...${NC}"
if PGPASSWORD="\$DATABASE_PASSWORD" psql -h localhost -p 5432 -U \$DATABASE_USER -d \$DATABASE_NAME -c "SELECT version();" > /dev/null 2>&1; then
    echo -e "\${GREEN}✅ Database connection successful!${NC}"
else
    echo -e "\${RED}❌ Database connection failed!${NC}"
fi

# Stop proxy
kill \$PROXY_PID 2>/dev/null || true

echo -e "\${BLUE}🎉 Cloud SQL connection test completed!${NC}"
EOF

chmod +x test-cloud-sql-connection.sh

echo -e "${GREEN}✅ Test script created: test-cloud-sql-connection.sh${NC}"

# Create a local development script
cat > start-local-proxy.sh << EOF
#!/bin/bash

# Start Local Cloud SQL Proxy for Development
# This script starts Cloud SQL Proxy for local development

set -e

# Configuration
PROJECT_ID="nice-azimuth-310713"
REGION="us-central1"
INSTANCE_NAME="orbitex-auth-db"
CONNECTION_NAME="\$PROJECT_ID:\$REGION:\$INSTANCE_NAME"

# Colors for output
RED='\\033[0;31m'
GREEN='\\033[0;32m'
YELLOW='\\033[1;33m'
BLUE='\\033[0;34m'
NC='\\033[0m' # No Color

echo -e "\${BLUE}🔌 Starting Local Cloud SQL Proxy${NC}"
echo -e "\${BLUE}================================${NC}"

# Check if cloud-sql-proxy is installed
if ! command -v cloud-sql-proxy >/dev/null 2>&1; then
    echo -e "\${RED}❌ Cloud SQL Proxy is not installed.${NC}"
    echo "Please run: ./setup-cloud-sql-proxy.sh"
    exit 1
fi

# Check if credentials file exists
if [ ! -f "cloud-sql-proxy-key.json" ]; then
    echo -e "\${RED}❌ Cloud SQL Proxy credentials file not found.${NC}"
    echo "Please run: ./setup-cloud-sql-proxy.sh"
    exit 1
fi

echo -e "\${YELLOW}🔌 Starting Cloud SQL Proxy for local development...${NC}"
echo -e "\${BLUE}📊 Connection: \$CONNECTION_NAME${NC}"
echo -e "\${BLUE}🌐 Local port: 5432${NC}"
echo -e "\${BLUE}🔑 Database URL: postgresql://postgres:orteTCF23r@localhost:5432/orbitex_auth_db${NC}"
echo -e "\${YELLOW}Press Ctrl+C to stop the proxy${NC}"

# Start Cloud SQL Proxy
cloud-sql-proxy --instances=\$CONNECTION_NAME --credentials-file=cloud-sql-proxy-key.json
EOF

chmod +x start-local-proxy.sh

echo -e "${GREEN}✅ Local development script created: start-local-proxy.sh${NC}"

echo -e "${BLUE}🎉 Cloud SQL Proxy setup completed!${NC}"
echo -e "${BLUE}================================${NC}"
echo -e "${GREEN}📋 Next steps:${NC}"
echo -e "1. Run: ./cloud-build-deploy-with-proxy.sh (for production deployment)"
echo -e "2. Run: ./start-local-proxy.sh (for local development)"
echo -e "3. Run: ./test-cloud-sql-connection.sh (to test connection)"
echo -e ""
echo -e "${YELLOW}⚠️  Important: Keep the cloud-sql-proxy-key.json file secure!${NC}"
echo -e "${YELLOW}⚠️  Add it to .gitignore to prevent accidental commits.${NC}"
