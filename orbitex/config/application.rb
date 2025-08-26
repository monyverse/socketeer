# encoding: UTF-8
# frozen_string_literal: true

require_relative "boot"

require "rails/all"

# Require the gems listed in Gemfile, including any gems
# you've limited to :test, :development, or :production.
Bundler.require(*Rails.groups)

# Enable YAML aliases for Rails 7
YAML.singleton_class.define_method(:load_file) do |file|
  YAML.load_file(file, aliases: true)
end

module orbitex
  class Application < Rails::Application
    # Initialize configuration defaults for originally generated Rails version.
    config.load_defaults 7.1

    # Please, add to the `ignore` list any other `lib` subdirectories that do
    # not contain `.rb` files, or that should not be reloaded or eager loaded.
    # Common ones are `templates`, `generators`, or `middleware`, for example.
    config.autoload_lib(ignore: %w(assets tasks))

    # Configuration for the application, engines, and railties goes here.
    #
    # These settings can be overridden in specific environments using the files
    # in config/environments, which are processed later.
    #
    # config.time_zone = "Central Time (US & Canada)"
    # config.eager_load_paths << Rails.root.join("extras")

    # High-frequency trading optimizations
    config.force_ssl = ENV.fetch('FORCE_SSL', 'false') == 'true'
    config.ssl_options = { hsts: { subdomains: true, preload: true } }
    
    # Performance optimizations
    config.active_record.dump_schema_after_migration = false
    config.active_record.verbose_query_logs = false
    
    # JSON parsing optimization
    config.active_support.use_standard_json_time_format = true
    config.active_support.time_precision = 3
    
    # Session store configuration
    config.session_store :redis_store, {
      servers: [{ host: ENV.fetch('REDIS_HOST', 'localhost'), port: ENV.fetch('REDIS_PORT', 6379) }],
      key: '_backend_rust_session',
      expire_after: 1.day
    }
    
    # Cache store configuration
    config.cache_store = :redis_cache_store, {
      url: ENV.fetch('REDIS_URL', 'redis://localhost:6379/1'),
      connect_timeout: 1,
      read_timeout: 0.5,
      write_timeout: 0.5
    }
    
    # Add custom middleware for high-frequency trading
    # config.middleware.use TradingMiddleware
    
    # CORS configuration for API access
    config.middleware.insert_before 0, Rack::Cors do
      allow do
        origins '*'
        resource '/api/*',
          methods: [:get, :post, :delete, :put, :patch, :options, :head],
          headers: :any,
          credentials: false,
          max_age: 86400
      end
    end
  end
end
