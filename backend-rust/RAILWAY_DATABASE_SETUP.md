# 🚀 Railway Database Setup Guide

This guide will help you connect your Orbitex backend to Railway-hosted PostgreSQL and Redis databases.

## 📋 Prerequisites

1. **Railway Account**: Sign up at [railway.app](https://railway.app)
2. **Railway CLI**: Install with `npm install -g @railway/cli`
3. **Railway Login**: Run `railway login`

## 🔧 Step 1: Create Railway Databases

### PostgreSQL Database
1. Go to your Railway dashboard
2. Click "New Project" → "Provision PostgreSQL"
3. Note down the connection details:
   - **DATABASE_URL**: `postgresql://username:password@host:port/database`

### Redis Database
1. In the same project, click "New" → "Provision Redis"
2. Note down the connection details:
   - **REDIS_URL**: `redis://username:password@host:port`

## 🔧 Step 2: Set Environment Variables

### Option A: Using the Setup Script (Recommended)
```bash
# Run the setup script
./railway-setup.sh
```

### Option B: Manual Setup
```bash
# Link to your Railway project
railway link --project YOUR_PROJECT_ID

# Set environment variables
railway variables set DATABASE_URL="your-postgresql-url"
railway variables set REDIS_URL="your-redis-url"
railway variables set RUN_MODE="production"
railway variables set JWT_SECRET="$(openssl rand -hex 32)"
```

## 🧪 Step 3: Test Database Connections

### Test Locally
```bash
# Set environment variables locally
export DATABASE_URL="your-postgresql-url"
export REDIS_URL="your-redis-url"

# Test connections
./test-railway-db.sh
```

### Test with Application
```bash
# Run the application with Railway databases
RUN_MODE=production cargo run
```

## 🚀 Step 4: Deploy to Railway

### Build and Deploy
```bash
# Deploy to Railway
railway up

# Or deploy with specific project
railway up --project YOUR_PROJECT_ID
```

### View Logs
```bash
# View deployment logs
railway logs

# Follow logs in real-time
railway logs --follow
```

## 🔍 Step 5: Verify Deployment

### Health Check
```bash
# Get your Railway app URL
railway status

# Test health endpoint
curl https://your-app.railway.app/health
```

### Database Connection Test
```bash
# Test database endpoints
curl https://your-app.railway.app/health/db
```

## 📊 Environment Variables Reference

| Variable | Description | Required | Example |
|----------|-------------|----------|---------|
| `DATABASE_URL` | PostgreSQL connection string | ✅ | `postgresql://user:pass@host:port/db` |
| `REDIS_URL` | Redis connection string | ✅ | `redis://user:pass@host:port` |
| `RUN_MODE` | Application mode | ✅ | `production` |
| `JWT_SECRET` | JWT signing secret | ✅ | `random-hex-string` |
| `RABBITMQ_URL` | RabbitMQ connection | ❌ | `amqp://guest:guest@localhost:5672` |
| `SMTP_HOST` | Email SMTP host | ❌ | `smtp.gmail.com` |
| `BITCOIN_RPC_URL` | Bitcoin RPC endpoint | ❌ | `https://bitcoin-rpc.example.com` |
| `ETHEREUM_RPC_URL` | Ethereum RPC endpoint | ❌ | `https://ethereum-rpc.example.com` |

## 🔧 Configuration Files

### Production Configuration
The application uses `config/production.toml` when `RUN_MODE=production`:

```toml
[database]
postgres_url = "${DATABASE_URL}"
pool_size = 20
max_connections = 50

[redis]
url = "${REDIS_URL}"
pool_size = 15
connection_timeout = 10
```

### Railway Configuration
`railway.json` configures the deployment:

```json
{
  "build": {
    "builder": "DOCKERFILE",
    "dockerfilePath": "Dockerfile"
  },
  "deploy": {
    "startCommand": "./target/release/orbitex-backend",
    "healthcheckPath": "/health"
  }
}
```

## 🐛 Troubleshooting

### Common Issues

1. **Connection Timeout**
   ```bash
   # Check if databases are accessible
   ./test-railway-db.sh
   ```

2. **Environment Variables Not Set**
   ```bash
   # Check Railway variables
   railway variables
   ```

3. **Build Failures**
   ```bash
   # Check build logs
   railway logs --build
   ```

4. **Application Crashes**
   ```bash
   # Check application logs
   railway logs --follow
   ```

### Database Migration
If you need to run database migrations:

```bash
# Set up database schema
cargo install sqlx-cli
sqlx database create --database-url "$DATABASE_URL"
sqlx migrate run --database-url "$DATABASE_URL"
```

## 🔒 Security Notes

1. **Never commit sensitive data** to version control
2. **Use Railway's built-in secrets management** for sensitive variables
3. **Rotate JWT secrets** regularly in production
4. **Enable SSL/TLS** for database connections in production

## 📈 Monitoring

### Railway Dashboard
- Monitor resource usage
- View logs and metrics
- Set up alerts

### Application Health
- Health endpoint: `/health`
- Database health: `/health/db`
- Metrics endpoint: `/metrics` (if enabled)

## 🎉 Success!

Once deployed, your Orbitex backend will be running on Railway with:
- ✅ PostgreSQL database for persistent data
- ✅ Redis for caching and sessions
- ✅ Automatic scaling and monitoring
- ✅ SSL/TLS encryption
- ✅ High availability

Your application will be available at: `https://your-app.railway.app`
