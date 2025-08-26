# frozen_string_literal: true

module ActiveRecord
  class Base
    def self.inherited(child)
      super
      unless child == ActiveRecord::SchemaMigration
        # validates_lengths_from_database
      end
    end
  end
end

# Rails 7 compatible configuration access
Rails.configuration.database_support_json = \
  ActiveRecord::Base.configurations.configs_for(env_name: Rails.env).first.configuration_hash['support_json']

Rails.configuration.database_adapter = \
  ActiveRecord::Base.configurations.configs_for(env_name: Rails.env).first.configuration_hash['adapter']
