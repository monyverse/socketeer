# 🚀 Orbitex Automation Scripts

This directory contains automated scripts to easily run the complete Orbitex trading platform without manual commands or JWT token management.

## 🎯 Quick Start (Recommended)

```bash
./quick-start.sh
```

This single command will:
- Start all backend services
- Start the frontend
- Start the admin dashboard
- Set up authentication automatically
- Provide you with direct links to access the platform

## 📋 Available Scripts

### 🚀 Startup Scripts

| Script | Purpose | Description |
|--------|---------|-------------|
| `./quick-start.sh` | **One-command startup** | Complete platform with authentication |
| `./start-all.sh` | Start all services | Backend + Frontend + Admin Dashboard |
| `./start-backend.sh` | Backend only | API server + matching engine |
| `./start-frontend.sh` | Frontend only | Next.js trading interface |

### 🛑 Shutdown Scripts

| Script | Purpose | Description |
|--------|---------|-------------|
| `./stop-all.sh` | Stop all services | Clean shutdown of everything |

### 🔍 Monitoring Scripts

| Script | Purpose | Description |
|--------|---------|-------------|
| `./status.sh` | Check service status | See what's running |
| `./test-api.sh` | Test API endpoints | Verify everything works |

## 🌐 Access URLs

After running `./quick-start.sh`, you can access:

- **Frontend**: http://localhost:3000
- **Trade Page**: http://localhost:3000/trade
- **Backend API**: http://localhost:3333
- **Orbisigner OAuth**: http://localhost:3330
- **Socketeer WebSocket**: ws://localhost:8081
- **Admin Dashboard**: http://localhost:5001

## 🔑 Authentication

**No manual JWT token management needed!**

- Demo user is automatically configured
- JWT tokens are handled by the frontend
- Login is automatic with demo credentials
- All API calls are authenticated automatically

## 📊 Demo User Credentials

- **Email**: john@orbisigner.io
- **Password**: (automatically handled)
- **Level**: 3 (full trading permissions)
- **Balance**: Pre-loaded with demo funds

## 🛠️ Troubleshooting

### Check Service Status
```bash
./status.sh
```

### View Logs
```bash
# Backend logs
tail -f backend.log

# Frontend logs  
tail -f frontend.log

# Matching engine logs
tail -f matching-engine.log
```

### Test API Endpoints
```bash
./test-api.sh
```

### Restart Everything
```bash
./stop-all.sh
./quick-start.sh
```

## 📁 Log Files

All logs are automatically created in the root directory:

- `backend.log` - Backend server logs
- `frontend.log` - Frontend development server logs
- `matching-engine.log` - Matching engine worker logs
- `admin-dashboard.log` - Admin dashboard logs

## 🔧 Advanced Usage

### Start Individual Services

If you only need specific services:

```bash
# Backend only
./start-backend.sh

# Frontend only  
./start-frontend.sh
```

### Manual Service Management

```bash
# Check what's running
./status.sh

# Stop everything
./stop-all.sh

# Start everything
./start-all.sh
```

## 🎯 Features Included

### ✅ Automated Authentication
- No manual JWT token management
- Demo user pre-configured
- Automatic login handling

### ✅ Complete Trading Platform
- Order creation and management
- Order book display
- Trade history
- Real-time updates
- WebSocket integration

### ✅ Admin Dashboard
- User management
- System monitoring
- Trading oversight
- Analytics dashboard

### ✅ Matching Engine
- Order matching
- Trade execution
- Event notifications
- AMQP integration

## 🚀 Getting Started

1. **Clone the repository** (if not already done)
2. **Run the quick start**:
   ```bash
   ./quick-start.sh
   ```
3. **Open your browser** to http://localhost:3000
4. **Start trading!** 🎉

That's it! No manual configuration, no JWT tokens to manage, no complex setup. Everything is automated and ready to use.

## 📞 Support

If you encounter any issues:

1. Check service status: `./status.sh`
2. View logs: `tail -f backend.log frontend.log`
3. Test API: `./test-api.sh`
4. Restart: `./stop-all.sh && ./quick-start.sh`

The platform is designed to be as simple as possible - just run `./quick-start.sh` and start trading! 🚀
