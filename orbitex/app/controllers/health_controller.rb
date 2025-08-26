# Health check controller for high-frequency crypto exchange
class HealthController < ApplicationController
  skip_before_action :verify_authenticity_token
  
  def index
    health_status = {
      status: 'healthy',
      timestamp: Time.current,
      version: ENV.fetch('APP_VERSION', '1.0.0'),
      environment: Rails.env,
      uptime: Process.clock_gettime(Process::CLOCK_MONOTONIC),
      memory_usage: memory_usage,
      database_status: database_status,
      redis_status: redis_status
    }
    
    render json: health_status, status: :ok
  end
  
  private
  
  def memory_usage
    if File.exist?('/proc/self/status')
      memory_line = File.read('/proc/self/status').lines.find { |line| line.start_with?('VmRSS:') }
      memory_line&.split&.last&.to_i || 0
    else
      # Fallback for non-Linux systems
      `ps -o rss= -p #{Process.pid}`.to_i
    end
  rescue
    0
  end
  
  def database_status
    ActiveRecord::Base.connection.execute('SELECT 1')
    'connected'
  rescue => e
    'error'
  end
  
  def redis_status
    Redis.new(url: ENV.fetch('REDIS_URL', 'redis://localhost:6379/0')).ping
    'connected'
  rescue => e
    'error'
  end
end
