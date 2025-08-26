# Rack Attack configuration for high-frequency crypto exchange
class Rack::Attack
  # Rate limiting for API endpoints
  throttle('api/ip', limit: 1000, period: 1.minute) do |req|
    req.ip if req.path.start_with?('/api/')
  end
  
  # Rate limiting for trading endpoints
  throttle('trading/ip', limit: 100, period: 1.minute) do |req|
    req.ip if req.path.include?('/trading/')
  end
  
  # Rate limiting for authentication
  throttle('auth/ip', limit: 10, period: 1.minute) do |req|
    req.ip if req.path.include?('/auth/')
  end
  
  # Rate limiting for order placement
  throttle('orders/ip', limit: 50, period: 1.minute) do |req|
    req.ip if req.path.include?('/orders/')
  end
  
  # Rate limiting for withdrawals
  throttle('withdrawals/ip', limit: 5, period: 1.hour) do |req|
    req.ip if req.path.include?('/withdrawals/')
  end
  
  # Block suspicious requests
  blocklist('block suspicious requests') do |req|
    # Block requests with suspicious headers
    req.get_header('HTTP_USER_AGENT')&.include?('bot') ||
    req.get_header('HTTP_USER_AGENT')&.include?('crawler') ||
    req.get_header('HTTP_USER_AGENT')&.include?('spider')
  end
  
  # Custom response for blocked requests
  self.blocklisted_responder = lambda do |env|
    [429, {'Content-Type' => 'application/json'}, [{error: 'Rate limit exceeded'}.to_json]]
  end
  
  # Custom response for throttled requests
  self.throttled_responder = lambda do |env|
    [429, {'Content-Type' => 'application/json'}, [{error: 'Too many requests'}.to_json]]
  end
  
  # Log blocked requests
  blocklist('log blocked requests') do |req|
    Rails.logger.warn "Blocked request from #{req.ip}: #{req.path}"
    false
  end
end
