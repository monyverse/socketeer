use std::env;
use backend_rust::config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set up environment variables for testing
    env::set_var("RUN_MODE", "production");
    env::set_var("DATABASE_URL", "postgresql://postgres:orteTCF23r@34.44.134.77:5432/orbitex_auth_db");
    env::set_var("REDIS_URL", "redis://10.8.45.99:6379");
    env::set_var("JWT_SECRET", "0ca368b9adc2aad05d3834f5aead1a647a3646cb34b7e05050890d0dc1b7da37");
    env::set_var("AUTH_SERVICE_URL", "https://orbitex-auth-service-976099405307.us-central1.run.app");

    println!("🔍 Testing configuration loading...");

    // Test configuration loading
    match Config::load() {
        Ok(config) => {
            println!("✅ Configuration loaded successfully!");
            println!("📊 Configuration details:");
            println!("  Database URL: {}", config.database.postgres_url);
            println!("  Redis URL: {}", config.redis.url);
            println!("  JWT Secret: [HIDDEN] ({} characters)", config.api.jwt_secret.len());
            println!("  Auth Service URL: {}", config.auth_service_url);
            println!("  API Host: {}", config.api.host);
            println!("  API Port: {}", config.api.port);
            
            // Test database connection
            println!("\n🔍 Testing database connection...");
            match backend_rust::database::Database::new(&config.database, &config.redis).await {
                Ok(db) => {
                    println!("✅ Database connection established!");
                    
                    // Test health check
                    match db.health_check().await {
                        Ok(_) => println!("✅ Database health check passed!"),
                        Err(e) => println!("❌ Database health check failed: {}", e),
                    }
                }
                Err(e) => println!("❌ Database connection failed: {}", e),
            }
        }
        Err(e) => {
            println!("❌ Configuration loading failed: {}", e);
            return Err(e.into());
        }
    }

    Ok(())
} 