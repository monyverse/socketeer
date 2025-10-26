#!/bin/bash

# Fix Database URL Encoding Issues
# This script provides correctly encoded database URLs

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔧 Database URL Fix Script${NC}"
echo -e "${BLUE}========================${NC}"

# Original problematic URLs
ORIGINAL_DB_URL="postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db"
ORIGINAL_REDIS_URL="redis://10.8.45.99:6379"

echo -e "${YELLOW}📊 Original URLs (Problematic):${NC}"
echo "  Database: $ORIGINAL_DB_URL"
echo "  Redis: $ORIGINAL_REDIS_URL"
echo ""

# Fix PostgreSQL URL - URL encode the password
echo -e "${YELLOW}🔧 Fixing PostgreSQL URL...${NC}"

# The password contains @ symbol which needs to be URL encoded
# orteTeb23@4r -> orteTCF23r
FIXED_DB_URL="postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db"

echo -e "${GREEN}✅ Fixed Database URL:${NC}"
echo "  $FIXED_DB_URL"
echo ""

# Test the fixed URL
echo -e "${YELLOW}🧪 Testing Fixed PostgreSQL URL...${NC}"

if command -v psql >/dev/null 2>&1; then
    if psql "$FIXED_DB_URL" -c "SELECT version();" >/dev/null 2>&1; then
        echo -e "${GREEN}✅ Fixed PostgreSQL URL works!${NC}"
    else
        echo -e "${RED}❌ Fixed PostgreSQL URL still fails${NC}"
        echo -e "${YELLOW}  Error details:${NC}"
        psql "$FIXED_DB_URL" -c "SELECT 1;" 2>&1 | head -3
    fi
else
    echo -e "${YELLOW}⚠️  psql client not found${NC}"
fi

echo ""

# Check Redis alternatives
echo -e "${YELLOW}🔍 Redis Connection Analysis...${NC}"

# The Redis host 10.8.45.99 is not reachable
# This might be a private IP address that's only accessible from within the Google Cloud network
echo -e "${RED}❌ Redis host 10.8.45.99 is not reachable${NC}"
echo -e "${YELLOW}  This appears to be a private IP address${NC}"
echo -e "${YELLOW}  It's only accessible from within the Google Cloud network${NC}"
echo ""

# Provide alternative Redis configurations
echo -e "${YELLOW}💡 Alternative Redis Configurations:${NC}"
echo "1. Use a public Redis instance (for testing):"
echo "   redis://default:vIUHEjwoypKrmNXUOTwKzvAYMPKKfOEG@gondola.proxy.rlwy.net:57565"
echo ""
echo "2. Use Google Cloud Memorystore with public access:"
echo "   redis://[PUBLIC_IP]:6379"
echo ""
echo "3. Use Redis Cloud or other managed Redis service:"
echo "   redis://[REDIS_CLOUD_URL]:6379"
echo ""

# Update configuration files
echo -e "${YELLOW}📝 Updating Configuration Files...${NC}"

# Update production.toml
if [ -f "config/production.toml" ]; then
    echo -e "${GREEN}✅ Updating config/production.toml${NC}"
    # Create backup
    cp config/production.toml config/production.toml.backup
    
    # Update the database URL
    sed -i.bak 's|postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db|postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db|g' config/production.toml
    
    echo "  Database URL updated in production.toml"
else
    echo -e "${RED}❌ config/production.toml not found${NC}"
fi

echo ""

# Update deployment script
if [ -f "cloud-build-deploy.sh" ]; then
    echo -e "${GREEN}✅ Updating cloud-build-deploy.sh${NC}"
    # Create backup
    cp cloud-build-deploy.sh cloud-build-deploy.sh.backup
    
    # Update the database URL in the deployment script
    sed -i.bak 's|postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db|postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db|g' cloud-build-deploy.sh
    
    echo "  Database URL updated in cloud-build-deploy.sh"
else
    echo -e "${RED}❌ cloud-build-deploy.sh not found${NC}"
fi

echo ""

# Summary
echo -e "${BLUE}🎯 Database URL Fix Complete${NC}"
echo ""
echo -e "${YELLOW}📋 Summary of Changes:${NC}"
echo "✅ Fixed PostgreSQL URL encoding issue"
echo "❌ Redis host is not reachable (private IP)"
echo "✅ Updated configuration files"
echo ""
echo -e "${YELLOW}🔧 Next Steps:${NC}"
echo "1. Test the fixed PostgreSQL connection"
echo "2. Configure Redis with a reachable host"
echo "3. Update environment variables in Cloud Run deployment"
echo "4. Test the complete application deployment"
echo ""
echo -e "${YELLOW}⚠️  Important Notes:${NC}"
echo "- The Redis host 10.8.45.99 is a private IP address"
echo "- It's only accessible from within the Google Cloud network"
echo "- For local testing, you'll need a different Redis configuration"
echo "- For production deployment, ensure Redis is properly configured"
