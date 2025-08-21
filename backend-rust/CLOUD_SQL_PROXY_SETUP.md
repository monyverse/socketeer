# Cloud SQL Proxy Setup Guide for Orbitex Backend

This guide explains how to set up and use Cloud SQL Proxy for secure database connections between Cloud Run and Cloud SQL.

## Overview

Cloud SQL Proxy provides secure access to your Cloud SQL instance without the need for authorized networks or IP addresses. It's the recommended way to connect to Cloud SQL from Cloud Run.

## Prerequisites

- Google Cloud CLI (`gcloud`) installed and authenticated
- Access to the Google Cloud project: `nice-azimuth-310713`
- PostgreSQL client tools (for testing)

## Quick Setup

### 1. Run the Setup Script

```bash
chmod +x setup-cloud-sql-proxy.sh
./setup-cloud-sql-proxy.sh
```

This script will:
- Create a Cloud SQL instance (if it doesn't exist)
- Set up the database and user
- Create a service account with necessary permissions
- Generate a service account key
- Create deployment and test scripts

### 2. Deploy with Cloud SQL Proxy

```bash
./cloud-build-deploy-with-proxy.sh
```

This will deploy your application to Cloud Run with Cloud SQL Proxy enabled.

## Manual Setup Steps

If you prefer to set up Cloud SQL Proxy manually:

### 1. Create Cloud SQL Instance

```bash
gcloud sql instances create orbitex-postgres-instance \
    --database-version=POSTGRES_14 \
    --tier=db-f1-micro \
    --region=us-central1 \
    --storage-type=SSD \
    --storage-size=10GB \
    --backup-start-time="02:00" \
    --maintenance-window-day=SUN \
    --maintenance-window-hour=02 \
    --availability-type=zonal \
    --storage-auto-increase \
    --require-ssl
```

### 2. Set Database Password

```bash
gcloud sql users set-password postgres \
    --instance=orbitex-postgres-instance \
    --password="orteTeb23@4r"
```

### 3. Create Database

```bash
gcloud sql databases create orbitex_auth_db \
    --instance=orbitex-postgres-instance
```

### 4. Create Service Account

```bash
gcloud iam service-accounts create cloud-sql-proxy-sa \
    --display-name="Cloud SQL Proxy Service Account"
```

### 5. Grant Permissions

```bash
gcloud projects add-iam-policy-binding nice-azimuth-310713 \
    --member="serviceAccount:cloud-sql-proxy-sa@nice-azimuth-310713.iam.gserviceaccount.com" \
    --role="roles/cloudsql.client"
```

### 6. Create Service Account Key

```bash
gcloud iam service-accounts keys create cloud-sql-proxy-key.json \
    --iam-account=cloud-sql-proxy-sa@nice-azimuth-310713.iam.gserviceaccount.com
```

## Local Development

### 1. Install Cloud SQL Proxy

```bash
# Download Cloud SQL Proxy
curl -o cloud-sql-proxy https://storage.googleapis.com/cloud-sql-connectors/cloud-sql-proxy/v2.8.1/cloud-sql-proxy.linux.amd64
chmod +x cloud-sql-proxy
sudo mv cloud-sql-proxy /usr/local/bin/
```

### 2. Start Local Proxy

```bash
./start-local-proxy.sh
```

This will start Cloud SQL Proxy locally, allowing your application to connect to the Cloud SQL instance via `localhost:5432`.

### 3. Test Connection

```bash
./test-cloud-sql-connection.sh
```

## Configuration Changes

### Environment Variables

The main change is in the `DATABASE_URL` environment variable:

**Before (direct connection):**
```
DATABASE_URL=postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db
```

**After (with Cloud SQL Proxy):**
```
DATABASE_URL=postgresql://postgres:orteTCF23r@localhost:5432/orbitex_auth_db
```

### Cloud Run Deployment

The deployment command now includes the `--add-cloudsql-instances` flag:

```bash
gcloud run deploy "orbitex-backend" \
    --image "gcr.io/nice-azimuth-310713/orbitex-backend:latest" \
    --platform managed \
    --region "us-central1" \
    --allow-unauthenticated \
    --memory 2Gi \
    --cpu 2 \
    --max-instances 10 \
    --min-instances 1 \
    --add-cloudsql-instances "nice-azimuth-310713:us-central1:orbitex-postgres-instance" \
    --set-env-vars "DATABASE_URL=postgresql://postgres:orteTCF23r@localhost:5432/orbitex_auth_db" \
    --set-env-vars "REDIS_URL=redis://10.8.45.99:6379" \
    --set-env-vars "JWT_SECRET=0ca368b9adc2aad05d3834f5aead1a647a3646cb34b7e05050890d0dc1b7da37" \
    --set-env-vars "AUTH_SERVICE_URL=https://orbitex-auth-service-976099405307.us-central1.run.app"
```

## Security Considerations

1. **Service Account Key**: Keep the `cloud-sql-proxy-key.json` file secure and never commit it to version control
2. **Network Security**: Cloud SQL Proxy uses encrypted connections
3. **IAM Permissions**: The service account has minimal required permissions
4. **SSL**: Cloud SQL instance is configured to require SSL connections

## Troubleshooting

### Common Issues

1. **Connection Refused**
   - Ensure Cloud SQL Proxy is running
   - Check that the service account has correct permissions
   - Verify the connection name format

2. **Authentication Failed**
   - Verify the database password is correct
   - Check that the user exists in the Cloud SQL instance

3. **Permission Denied**
   - Ensure the service account has `roles/cloudsql.client` role
   - Check that the service account key is valid

### Debug Commands

```bash
# Check Cloud SQL instance status
gcloud sql instances describe orbitex-postgres-instance

# List databases
gcloud sql databases list --instance=orbitex-postgres-instance

# List users
gcloud sql users list --instance=orbitex-postgres-instance

# Check service account permissions
gcloud projects get-iam-policy nice-azimuth-310713 \
    --flatten="bindings[].members" \
    --format="table(bindings.role)" \
    --filter="bindings.members:cloud-sql-proxy-sa@nice-azimuth-310713.iam.gserviceaccount.com"
```

### Logs

```bash
# View Cloud Run logs
gcloud logs tail --service=orbitex-backend --region=us-central1

# View Cloud SQL logs
gcloud sql logs tail --instance=orbitex-postgres-instance
```

## Migration from Direct Connection

If you're migrating from a direct connection to Cloud SQL Proxy:

1. **Backup Data**: Export your current database
2. **Update Configuration**: Change `DATABASE_URL` to use `localhost:5432`
3. **Deploy**: Use the new deployment script
4. **Verify**: Test the connection and functionality
5. **Cleanup**: Remove old connection configurations

## Cost Considerations

- **Cloud SQL**: Pay for the database instance (db-f1-micro is the smallest tier)
- **Cloud Run**: No additional cost for Cloud SQL Proxy integration
- **Network**: No additional network costs

## Best Practices

1. **Use Connection Pooling**: Configure your application to use connection pooling
2. **Monitor Connections**: Set up monitoring for database connections
3. **Backup Strategy**: Configure automated backups
4. **Security Updates**: Keep Cloud SQL Proxy updated
5. **Testing**: Always test in a staging environment first

## Support

For issues with Cloud SQL Proxy:
- [Cloud SQL Proxy Documentation](https://cloud.google.com/sql/docs/postgres/connect-admin-proxy)
- [Cloud SQL Proxy GitHub Repository](https://github.com/GoogleCloudPlatform/cloud-sql-proxy)
- [Cloud SQL Documentation](https://cloud.google.com/sql/docs/postgres)
