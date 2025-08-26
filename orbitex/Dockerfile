# Use Ruby 3.3 (latest stable)
FROM ruby:3.3.9

# Install system dependencies
RUN apt-get update -qq && apt-get install -y \
    build-essential \
    libpq-dev \
    nodejs \
    npm \
    curl \
    git \
    vim \
    && rm -rf /var/lib/apt/lists/*

# Install Yarn
RUN npm install -g yarn

# Set working directory
WORKDIR /home/app

# Copy Gemfile and Gemfile.lock
COPY Gemfile Gemfile.lock ./

# Configure Bundler and install gems
RUN bundle config --global frozen 0 \
    && bundle config set --local deployment 'false' \
    && bundle config set --local path 'vendor/bundle' \
    && bundle install

# Copy package.json and yarn.lock (if you have them)
COPY package*.json yarn.lock* ./

# Install Node.js dependencies if package.json exists
RUN if [ -f "package.json" ]; then yarn install --frozen-lockfile; fi

# Copy the rest of the application
COPY . .

# Create necessary directories
RUN mkdir -p tmp/cache tmp/pids tmp/sockets log

# Set permissions
RUN chmod +x bin/rails

# Expose port 3000
EXPOSE 3000

# Default command
CMD ["bundle", "exec", "rails", "server", "-b", "0.0.0.0"]