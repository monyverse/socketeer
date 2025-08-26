class TestController < ApplicationController
  skip_before_action :verify_authenticity_token
  
  def index
    render json: { 
      status: 'success', 
      message: 'Rails 7.1.5.2 with Ruby 3.3.9 is running successfully!',
      timestamp: Time.current,
      rails_version: Rails.version,
      ruby_version: RUBY_VERSION,
      environment: Rails.env
    }
  end
end
