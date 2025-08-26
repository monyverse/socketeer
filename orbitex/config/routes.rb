# frozen_string_literal: true

orbitex::Application.routes.draw do

  get '/swagger', to: 'swagger#index'
  get '/test', to: 'test#index'
  get '/health', to: 'health#index'

  # mount API::Mount => API::Mount::PREFIX
end
