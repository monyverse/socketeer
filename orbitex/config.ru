# frozen_string_literal: true

# This file is used by Rack-based servers to start the application.
require ::File.expand_path('../config/environment', __FILE__)
require 'rack/cors'

relative_url_root = Rails.application.config.relative_url_root || '/'

map relative_url_root do
  use Rack::Cors do
    allow do
      origins '*'
      resource '/api/*',
        methods: %i[get post delete put patch options head],
        headers: :any,
        credentials: false,
        max_age: 86400
    end
  end
  run Rails.application
end
