# 🚀 Deploy Orbitex Backend to Render

## ✅ Repository Setup Complete!

The Orbitex backend has been successfully pushed to: **https://github.com/monyverse/orbitex-oldbackend.git**

## 📋 Deployment Steps

### 1. Connect Repository to Render

1. Go to [Render Dashboard](https://dashboard.render.com)
2. Click **"New +"** → **"Blueprint"**
3. Connect your GitHub account if not already connected
4. Select the repository: **`monyverse/orbitex-oldbackend`**
5. Select the branch: **`frontend`**
6. Click **"Connect"**

### 2. Configure Services

The `render.yaml` file will automatically configure:

#### 🏗️ Services to be deployed:
- **Main Web Service** (`orbitex-backend`) - Ruby on Rails API
- **Background Worker** (`orbitex-sidekiq`) - Sidekiq for job processing
- **PostgreSQL Database** (`orbitex-postgres`) - Production database
- **Redis Cache** (`orbitex-redis`) - Session storage & caching

#### 🔧 Environment Variables (Auto-configured):
- `DATABASE_URL` - PostgreSQL connection string
- `REDIS_URL` - Redis connection string
- `JWT_SECRET` - Auto-generated JWT secret
- `API_KEY_SECRET` - Auto-generated API key secret
- `ENCRYPTION_KEY` - Auto-generated encryption key
- `RAILS_ENV` - Set to production
- `AUTH_SERVICE_URL` - Points to auth service
- `ORBISIGNER_URL` - Points to orbisigner service

### 3. Deploy

1. Click **"Apply"** in the Render dashboard
2. Render will automatically:
   - Build the Ruby on Rails application
   - Set up PostgreSQL and Redis databases
   - Configure all environment variables
   - Deploy the web service and worker

### 4. Monitor Deployment

- Check the **"Events"** tab for build progress
- Monitor **"Logs"** for any issues
- Verify **"Health Checks"** are passing

## 🔗 Service URLs

After deployment, you'll get:
- **Main API**: `https://orbitex-backend.onrender.com`
- **Health Check**: `https://orbitex-backend.onrender.com/health`
- **API Documentation**: `https://orbitex-backend.onrender.com/api/v2/swagger`

## 🧪 Testing the Deployment

Use the included test script:
```bash
./test-api.sh https://orbitex-backend.onrender.com
```

## 📊 Monitoring

- **Render Dashboard**: Monitor service health and logs
- **Database**: PostgreSQL connection and performance
- **Cache**: Redis connection and memory usage
- **Background Jobs**: Sidekiq queue status

## 🔄 Continuous Deployment

Once connected, any push to the `frontend` branch will automatically trigger a new deployment.

## 🆘 Troubleshooting

### Common Issues:
1. **Build Failures**: Check Ruby version compatibility
2. **Database Connection**: Verify DATABASE_URL is set correctly
3. **Redis Connection**: Check REDIS_URL configuration
4. **Environment Variables**: Ensure all required vars are set

### Support:
- Check Render logs for detailed error messages
- Verify all dependencies are in Gemfile
- Ensure database migrations run successfully

---

**🎉 Your Orbitex backend is now ready for deployment to Render!**
