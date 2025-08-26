# encoding: UTF-8
# frozen_string_literal: true

Rails.application.configure do
  if ENV["REDIS_CLUSTER"] == "true"
    config.cache_store = :redis_cache_store, { 
      driver: :hiredis, 
      cluster: [ENV.fetch('REDIS_URL', 'redis://localhost:6379/0')], 
      password: ENV.fetch('REDIS_PASSWORD', nil) 
    }
  else
    config.cache_store = :redis_cache_store, { 
      driver: :hiredis, 
      url: ENV.fetch('REDIS_URL', 'redis://localhost:6379/0') 
    }
  end
end
