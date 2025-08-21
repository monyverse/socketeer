# Orbitex Backend & Auth Service Deployment Guide

## Overview
This guide covers deploying the Orbitex backend and authentication services to Google Cloud Run using PostgreSQL 17 and Redis 7.2 instances.

## Prerequisites

### 1. Google Cloud Setup
- Google Cloud account with billing enabled
- Google Cloud CLI (gcloud) installed and authenticated
- Cloud Build API enabled
- Cloud Run API enabled

### 2. Database Instances
- **PostgreSQL 17**: `34.44.134.77:5432`
  - Database: `orbitex_auth_db`
  - User: `postgres`
  - Password: `orteTeb23@4r`
- **Redis 7.2**: `10.8.45.99:6379`
  - No password required

### 3. Project Configuration
- Project ID: `orbitex-exchange-976099405307`
- Region: `us-central1`

## Deployment Steps

### Step 1: Verify Google Cloud Authentication
```bash
# Check if authenticated
gcloud auth list

# If not authenticated, run:
gcloud auth login
gcloud config set project orbitex-exchange-976099405307
```

### Step 2: Deploy Auth Service
```bash
cd auth-service
chmod +x cloud-build-deploy.sh
./cloud-build-deploy.sh
```

### Step 3: Deploy Backend Service
```bash
cd backend-rust
chmod +x cloud-build-deploy.sh
./cloud-build-deploy.sh
```

### Step 4: Verify Deployment
```bash
# Check auth service
curl https://orbitex-auth-service-976099405307.us-central1.run.app/health

# Check backend service
curl https://orbitex-backend-976099405307.us-central1.run.app/health
```

## Service URLs

### Production URLs
- **Auth Service**: `https://orbitex-auth-service-976099405307.us-central1.run.app`
- **Backend Service**: `https://orbitex-backend-976099405307.us-central1.run.app`

### WebSocket URLs
- **Backend WebSocket**: `wss://orbitex-backend-976099405307.us-central1.run.app`

## Environment Variables

### Auth Service Environment Variables
```bash
DATABASE_URL=postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db
REDIS_URL=redis://10.8.45.99:6379
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
NODE_ENV=production
```

### Backend Service Environment Variables
```bash
DATABASE_URL=postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db
REDIS_URL=redis://10.8.45.99:6379
AUTH_SERVICE_URL=https://orbitex-auth-service-976099405307.us-central1.run.app
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
NODE_ENV=production
```

## Database Configuration

### PostgreSQL 17 Connection Details
- **Host**: `34.44.134.77`
- **Port**: `5432`
- **Database**: `orbitex_auth_db`
- **Username**: `postgres`
- **Password**: `orteTeb23@4r`
- **Connection String**: `postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db`

### Redis 7.2 Connection Details
- **Host**: `10.8.45.99`
- **Port**: `6379`
- **Password**: None
- **Connection String**: `redis://10.8.45.99:6379`

## Monitoring and Logs

### View Service Logs
```bash
# Auth service logs
gcloud logs tail --service=orbitex-auth-service --region=us-central1

# Backend service logs
gcloud logs tail --service=orbitex-backend --region=us-central1
```

### Service Information
```bash
# Auth service details
gcloud run services describe orbitex-auth-service --region=us-central1

# Backend service details
gcloud run services describe orbitex-backend --region=us-central1
```

## Health Checks

### Auth Service Health Endpoint
```bash
curl https://orbitex-auth-service-976099405307.us-central1.run.app/health
```

### Backend Service Health Endpoint
```bash
curl https://orbitex-backend-976099405307.us-central1.run.app/health
```

## Troubleshooting

### Common Issues

1. **Authentication Error**
   ```bash
   gcloud auth login
   gcloud config set project orbitex-exchange-976099405307
   ```

2. **Database Connection Issues**
   - Verify PostgreSQL instance is running
   - Check firewall rules allow connections
   - Verify credentials are correct

3. **Redis Connection Issues**
   - Verify Redis instance is running
   - Check network connectivity
   - Verify no password is required

4. **Service Deployment Failures**
   - Check Cloud Build logs
   - Verify Dockerfile is correct
   - Check resource limits

### Useful Commands

```bash
# List all Cloud Run services
gcloud run services list --region=us-central1

# Update service configuration
gcloud run services update SERVICE_NAME --region=us-central1 --set-env-vars=KEY=VALUE

# Delete service
gcloud run services delete SERVICE_NAME --region=us-central1

# View service traffic
gcloud run services describe SERVICE_NAME --region=us-central1 --format="value(spec.traffic)"
```

## Security Considerations

1. **JWT Secrets**: Change the default JWT secret in production
2. **Database Passwords**: Use Google Secret Manager for sensitive data
3. **CORS**: Configure CORS properly for production domains
4. **HTTPS**: All Cloud Run services use HTTPS by default
5. **Authentication**: Consider implementing proper authentication for admin endpoints

## Performance Optimization

1. **Resource Allocation**: Adjust CPU and memory based on load
2. **Concurrency**: Optimize concurrency settings
3. **Scaling**: Configure min/max instances based on traffic patterns
4. **Caching**: Leverage Redis for session and data caching

## Next Steps

1. **Frontend Integration**: Update frontend applications to use the new service URLs
2. **Monitoring**: Set up Cloud Monitoring and alerting
3. **CI/CD**: Implement automated deployment pipelines
4. **Backup**: Set up database backup strategies
5. **SSL**: Configure custom domains with SSL certificates

## Support

For deployment issues or questions:
1. Check Google Cloud Console logs
2. Review service configuration files
3. Test database connectivity
4. Verify environment variables
5. Check service health endpoints
