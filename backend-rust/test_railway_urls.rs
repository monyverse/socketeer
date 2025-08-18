use orbitex_backend::config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set up basic logging
    tracing_subscriber::fmt::init();
    
    println!("Loading configuration...");
    let config = Config::load()?;
    
    println!("Configuration loaded successfully!");
    println!("PostgreSQL URL: {}", config.database.postgres_url);
    println!("Redis URL: {}", config.redis.url);
    println!("Run mode: {}", std::env::var("RUN_MODE").unwrap_or_else(|_| "not set".into()));
    
    Ok(())
}
