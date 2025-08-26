# Puma configuration optimized for high-frequency crypto exchange
# Maximum performance with minimal memory footprint

# Thread pool settings for high concurrency
threads_count = ENV.fetch("RAILS_MAX_THREADS") { 16 }
threads threads_count, threads_count

# Worker processes for CPU-intensive crypto operations
workers ENV.fetch("WEB_CONCURRENCY") { 4 }

# Preload app for better performance
preload_app!

# Worker timeout for long-running crypto operations
worker_timeout 3600

# Worker boot timeout
worker_boot_timeout 60

# Worker shutdown timeout
worker_shutdown_timeout 30

# Port configuration
port ENV.fetch("PORT") { 3000 }

# Environment
environment ENV.fetch("RAILS_ENV") { "development" }

# Bind to all interfaces for container deployment
bind "tcp://0.0.0.0:#{ENV.fetch('PORT') { 3000 }}"

# SSL configuration for production
if ENV['RAILS_ENV'] == 'production'
  ssl_bind '0.0.0.0', '9292', {
    key: ENV['SSL_KEY_PATH'],
    cert: ENV['SSL_CERT_PATH'],
    verify_mode: 'none'
  }
end

# Worker killer for memory management
before_fork do
  ActiveRecord::Base.connection_pool.disconnect! if defined?(ActiveRecord)
end

on_worker_boot do
  ActiveRecord::Base.establish_connection if defined?(ActiveRecord)
  
  # Initialize Redis connection pool
  $redis = ConnectionPool.new(size: 5, timeout: 5) do
    Redis.new(url: ENV['REDIS_URL'])
  end
end

# Graceful shutdown
on_worker_shutdown do
  puts "Worker shutting down..."
end

# Logging configuration
quiet

# Performance tuning
worker_connections 1024
backlog 2048
tcp_nopush true
tcp_nodelay true
