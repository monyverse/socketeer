# Google Cloud Platform Deployment Guide

This guide will help you deploy the Orbitex backend application to Google Cloud Platform using Cloud Run.

## Prerequisites

### 1. Google Cloud CLI Installation
```bash
# Install Google Cloud CLI
curl https://sdk.cloud.google.com | bash
exec -l $SHELL

# Initialize gcloud
gcloud init
```

### 2. Docker Installation
```bash
# Install Docker (if not already installed)
# macOS: https://docs.docker.com/desktop/mac/install/
# Ubuntu: https://docs.docker.com/engine/install/ubuntu/
```

### 3. Project Setup
```bash
# Create a new Google Cloud project (or use existing)
gcloud projects create orbitex-exchange --name="Orbitex Exchange"

# Set the project
gcloud config set project orbitex-exchange

# Enable billing for the project
# Go to: https://console.cloud.google.com/billing
```

## Deployment Options

### Option 1: Automated Deployment Script

Use the provided deployment script for a complete automated deployment:

```bash
# Make the script executable
chmod +x google-cloud-deploy.sh

# Run the deployment
./google-cloud-deploy.sh
```

### Option 2: Manual Deployment

Follow these steps for manual deployment:

#### Step 1: Enable Required APIs
```bash
gcloud services enable cloudbuild.googleapis.com
gcloud services enable run.googleapis.com
gcloud services enable containerregistry.googleapis.com
gcloud services enable sqladmin.googleapis.com
gcloud services enable redis.googleapis.com
```

#### Step 2: Configure Docker
```bash
gcloud auth configure-docker
```

#### Step 3: Build and Push Docker Image
```bash
# Build the image
docker build -t gcr.io/orbitex-exchange/orbitex-backend:latest .

# Push to Google Container Registry
docker push gcr.io/orbitex-exchange/orbitex-backend:latest
```

#### Step 4: Deploy to Cloud Run
```bash
gcloud run deploy orbitex-backend \
    --image gcr.io/orbitex-exchange/orbitex-backend:latest \
    --platform managed \
    --region us-central1 \
    --allow-unauthenticated \
    --port 3000 \
    --memory 2Gi \
    --cpu 2 \
    --max-instances 10 \
    --min-instances 1 \
    --set-env-vars "RUN_MODE=production" \
    --set-env-vars "DATABASE_URL=postgresql://postgres:glwUgZWFHkmNJoyBXKKdVZXKsadoaFFc@hopper.proxy.rlwy.net:47945/railway" \
    --set-env-vars "REDIS_URL=redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565" \
    --set-env-vars "JWT_SECRET=your-production-jwt-secret-change-this-in-production"
```

### Option 3: Cloud Build (CI/CD)

For automated CI/CD with Cloud Build:

#### Step 1: Connect Repository
```bash
# Connect your GitHub repository to Cloud Build
# Go to: https://console.cloud.google.com/cloud-build/triggers
```

#### Step 2: Create Build Trigger
```bash
# Create a trigger that builds on push to main branch
gcloud builds triggers create github \
    --repo-name=OrbitexExchange \
    --repo-owner=your-username \
    --branch-pattern="^main$" \
    --build-config=cloudbuild.yaml
```

#### Step 3: Push to Trigger Build
```bash
# Push to main branch to trigger automatic deployment
git push origin main
```

## Configuration

### Environment Variables

The following environment variables are configured:

- `RUN_MODE`: Set to "production"
- `DATABASE_URL`: Railway PostgreSQL connection string
- `REDIS_URL`: Railway Redis connection string
- `JWT_SECRET`: JWT signing secret (change in production)
- `RUST_LOG`: Logging level

### Resource Configuration

- **Memory**: 2GB
- **CPU**: 2 vCPUs
- **Min Instances**: 1 (always running)
- **Max Instances**: 10 (auto-scaling)
- **Port**: 3000

### Health Checks

- **Liveness Probe**: `/health` endpoint
- **Readiness Probe**: `/health` endpoint
- **Initial Delay**: 30 seconds
- **Period**: 10 seconds

## Monitoring and Logging

### View Logs
```bash
# View real-time logs
gcloud logs tail --service=orbitex-backend --region=us-central1

# View recent logs
gcloud logs read --service=orbitex-backend --region=us-central1 --limit=50
```

### Monitor Performance
```bash
# View service metrics
gcloud run services describe orbitex-backend --region=us-central1
```

### Set up Monitoring
1. Go to Google Cloud Console
2. Navigate to Monitoring
3. Create custom dashboards for:
   - Request latency
   - Error rates
   - CPU/Memory usage
   - Request volume

## Security

### IAM Permissions
```bash
# Grant necessary permissions
gcloud projects add-iam-policy-binding orbitex-exchange \
    --member="serviceAccount:your-service-account@orbitex-exchange.iam.gserviceaccount.com" \
    --role="roles/run.admin"

gcloud projects add-iam-policy-binding orbitex-exchange \
    --member="serviceAccount:your-service-account@orbitex-exchange.iam.gserviceaccount.com" \
    --role="roles/storage.admin"
```

### Secrets Management
For production, use Google Secret Manager:

```bash
# Create secrets
echo -n "your-production-jwt-secret" | gcloud secrets create jwt-secret --data-file=-

# Update deployment to use secrets
gcloud run services update orbitex-backend \
    --region=us-central1 \
    --set-secrets=JWT_SECRET=jwt-secret:latest
```

## Scaling and Performance

### Auto-scaling Configuration
- **Min Instances**: 1 (reduces cold start)
- **Max Instances**: 10 (cost control)
- **CPU Utilization**: 60% (default)

### Performance Optimization
- **CPU Throttling**: Disabled for better performance
- **Startup CPU Boost**: Enabled for faster startup
- **Container Concurrency**: 80 requests per container

## Cost Optimization

### Resource Limits
- **Memory**: 2GB (adequate for most workloads)
- **CPU**: 2 vCPUs (good performance/cost ratio)
- **Max Instances**: 10 (prevents runaway costs)

### Monitoring Costs
```bash
# View cost breakdown
gcloud billing accounts list
gcloud billing projects describe orbitex-exchange
```

## Troubleshooting

### Common Issues

#### 1. Build Failures
```bash
# Check build logs
gcloud builds log [BUILD_ID]

# Verify Dockerfile
docker build --no-cache .
```

#### 2. Deployment Failures
```bash
# Check service logs
gcloud logs read --service=orbitex-backend --region=us-central1

# Verify environment variables
gcloud run services describe orbitex-backend --region=us-central1
```

#### 3. Health Check Failures
```bash
# Test health endpoint locally
curl http://localhost:3000/health

# Check service configuration
gcloud run services describe orbitex-backend --region=us-central1
```

### Debug Commands
```bash
# Get service URL
gcloud run services describe orbitex-backend --region=us-central1 --format='value(status.url)'

# Test service
curl https://your-service-url/health

# View service details
gcloud run services describe orbitex-backend --region=us-central1
```

## Next Steps

After successful deployment:

1. **Update Frontend**: Point frontend to the new Cloud Run URL
2. **Set up Monitoring**: Configure alerts and dashboards
3. **Security Hardening**: Implement proper secrets management
4. **Performance Tuning**: Monitor and optimize based on usage
5. **Backup Strategy**: Set up database backups
6. **Disaster Recovery**: Plan for service recovery

## Support

For issues with Google Cloud Platform:
- [Google Cloud Documentation](https://cloud.google.com/docs)
- [Cloud Run Documentation](https://cloud.google.com/run/docs)
- [Google Cloud Support](https://cloud.google.com/support)
