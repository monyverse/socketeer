# Orbitex Backend Deployment Guide

This guide covers deploying the Orbitex trading exchange backend to various cloud platforms.

## Prerequisites

- Rust 1.75+ installed
- Docker and Docker Compose installed
- Git repository with your code
- Cloud provider accounts (Railway, DigitalOcean, AWS, GCP, etc.)

## Quick Start

### 1. Local Development

```bash
# Navigate to the backend directory
cd backend-rust

# Run locally with Docker Compose
./deploy.sh local
```

This will start all services locally:
- API Gateway: http://localhost:3000
- Matching Engine: http://localhost:8080
- Grafana: http://localhost:3001
- Prometheus: http://localhost:9090

### 2. Build the Application

```bash
# Build Rust application
./deploy.sh build

# Build Docker image
./deploy.sh docker
```

## Cloud Deployment Options

### Option 1: Railway (Recommended for Rust)

Railway is excellent for Rust applications and provides easy deployment with managed databases.

#### Setup:
1. Install Railway CLI:
```bash
npm install -g @railway/cli
```

2. Login to Railway:
```bash
railway login
```

3. Deploy:
```bash
./deploy.sh railway
```

#### Environment Variables to Set in Railway:
- `DATABASE_URL`: PostgreSQL connection string
- `REDIS_URL`: Redis connection string
- `RABBITMQ_URL`: RabbitMQ connection string
- `JWT_SECRET`: Secret key for JWT tokens
- `RUST_LOG`: Log level (info, debug, etc.)

### Option 2: DigitalOcean App Platform

DigitalOcean provides managed Kubernetes and App Platform for easy deployment.

#### Setup:
1. Install DigitalOcean CLI:
```bash
# macOS
brew install doctl

# Linux
snap install doctl
```

2. Authenticate:
```bash
doctl auth init
```

3. Deploy:
```bash
./deploy.sh digitalocean
```

### Option 3: AWS ECS with Fargate

For production workloads with high availability.

#### Setup:
1. Install AWS CLI and configure:
```bash
aws configure
```

2. Create ECR repository:
```bash
aws ecr create-repository --repository-name orbitex-backend
```

3. Deploy:
```bash
./deploy.sh aws
```

### Option 4: Google Cloud Run

Serverless deployment with automatic scaling.

#### Setup:
1. Install Google Cloud SDK:
```bash
# macOS
brew install google-cloud-sdk

# Linux
curl https://sdk.cloud.google.com | bash
```

2. Authenticate and set project:
```bash
gcloud auth login
gcloud config set project YOUR_PROJECT_ID
```

3. Deploy:
```bash
./deploy.sh gcp
```

### Option 5: Heroku

Simple deployment with managed services.

#### Setup:
1. Install Heroku CLI:
```bash
# macOS
brew install heroku

# Linux
curl https://cli-assets.heroku.com/install.sh | sh
```

2. Login:
```bash
heroku login
```

3. Deploy:
```bash
./deploy.sh heroku
```

## Environment Variables

Set these environment variables in your cloud platform:

### Required Variables:
```bash
DATABASE_URL=postgresql://username:password@host:port/database
REDIS_URL=redis://username:password@host:port
RABBITMQ_URL=amqp://username:password@host:port
JWT_SECRET=your-super-secret-jwt-key
RUST_LOG=info
```

### Optional Variables:
```bash
RUST_BACKTRACE=1
MATCHING_ENGINE_URL=http://matching-engine:8080
MARKET_DATA_URL=http://market-data:8081
BITCOIN_RPC_URL=http://bitcoin-node:8332
ETHEREUM_RPC_URL=http://ethereum-node:8545
SMTP_HOST=smtp.gmail.com
SMTP_USERNAME=your-email@gmail.com
SMTP_PASSWORD=your-app-password
SMTP_FROM=noreply@yourdomain.com
```

## Database Setup

### PostgreSQL
The application requires PostgreSQL with the following extensions:
- `uuid-ossp`
- `pgcrypto`

### Redis
Used for caching and session storage.

### RabbitMQ
Used for message queuing between services.

## Monitoring and Observability

### Health Checks
The application exposes health check endpoints:
- `/health` - Basic health check
- `/health/detailed` - Detailed health check with dependencies

### Metrics
Prometheus metrics are available at `/metrics` for monitoring:
- Request rates and latencies
- Database connection pool status
- Trading metrics
- System resource usage

### Logging
Structured logging with different levels:
- `RUST_LOG=error` - Only errors
- `RUST_LOG=info` - Info and errors (recommended for production)
- `RUST_LOG=debug` - Debug, info, and errors

## Security Considerations

### Production Checklist:
- [ ] Use strong, unique JWT secrets
- [ ] Enable HTTPS/TLS
- [ ] Set up proper CORS origins
- [ ] Configure rate limiting
- [ ] Use managed databases with encryption
- [ ] Set up monitoring and alerting
- [ ] Regular security updates
- [ ] Backup strategy

### Secrets Management:
- Use your cloud provider's secrets management service
- Never commit secrets to version control
- Rotate secrets regularly

## Scaling Considerations

### Horizontal Scaling:
- The application is stateless and can be scaled horizontally
- Use load balancers for multiple instances
- Consider using managed Kubernetes for complex deployments

### Performance Optimization:
- Enable connection pooling for databases
- Use Redis for caching
- Monitor and optimize database queries
- Consider using CDN for static assets

## Troubleshooting

### Common Issues:

1. **Build Failures**:
   - Ensure Rust 1.75+ is installed
   - Check all dependencies are available
   - Verify Docker is running

2. **Database Connection Issues**:
   - Verify database URL format
   - Check network connectivity
   - Ensure database is accessible from deployment environment

3. **Memory Issues**:
   - Increase memory allocation for the container
   - Monitor memory usage with metrics
   - Consider optimizing the application

4. **Performance Issues**:
   - Check database query performance
   - Monitor Redis cache hit rates
   - Review application logs for bottlenecks

### Debug Commands:
```bash
# Check application logs
docker logs <container-name>

# Check health status
curl http://localhost:3000/health

# Check metrics
curl http://localhost:9090/metrics

# Database connection test
cargo run --bin db-test
```

## Support

For deployment issues:
1. Check the application logs
2. Verify environment variables
3. Test locally first
4. Check cloud provider documentation
5. Review this deployment guide

## Next Steps

After successful deployment:
1. Set up monitoring and alerting
2. Configure backups
3. Set up CI/CD pipelines
4. Implement security best practices
5. Plan for scaling
