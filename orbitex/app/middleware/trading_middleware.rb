# Custom middleware for high-frequency crypto exchange
class TradingMiddleware
  def initialize(app)
    @app = app
  end

  def call(env)
    # Add request timing for performance monitoring
    start_time = Time.current
    
    # Add trading-specific headers
    env['HTTP_X_TRADING_TIMESTAMP'] = start_time.to_i.to_s
    env['HTTP_X_REQUEST_ID'] = SecureRandom.uuid
    
    # Call the next middleware
    status, headers, response = @app.call(env)
    
    # Add performance headers
    end_time = Time.current
    duration = ((end_time - start_time) * 1000).round(2)
    
    headers['X-Response-Time'] = "#{duration}ms"
    headers['X-Request-ID'] = env['HTTP_X_REQUEST_ID']
    
    # Log slow requests for trading operations
    if duration > 100 && env['PATH_INFO'].include?('/api/trading')
      Rails.logger.warn "Slow trading request: #{env['PATH_INFO']} took #{duration}ms"
    end
    
    [status, headers, response]
  end
end
