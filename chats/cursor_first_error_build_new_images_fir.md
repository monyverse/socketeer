# First error build new images first and also add @socketeer/
_Exported on 16/10/2025 at 3:49:30 GMT+2 from Cursor (1.7.44)_

---

**User**

Fix error build new docker images and containers for @socketeer/ @orbitex-clean/ @orbisigner/ @frontend/ @admin-dashboard/  first for @ and also  make sure rabbitmq image, redis image, postgres 16 image,  influxdb image are connected and working ,  deploy@docker-deploy.sh @docker-compose.full.yml 

---

**Cursor**

I'll help you fix the Docker deployment issues and ensure all services are properly configured. Let me first examine the current state and identify the problems.


Now let me check the existing Dockerfiles and examine the structure of the missing services:


Now let me check if there are Dockerfiles for frontend and admin-dashboard:


Now I'll fix the docker-compose.full.yml file. I can see several issues:

1. The `adminer` service has an invalid `condition` property
2. Missing services: `socketeer`, `frontend`, `admin-dashboard`
3. Some services reference `db` instead of `postgres`
4. Missing Dockerfiles for frontend and admin-dashboard

Let me fix these issues:


```dockercompose
version: '3.8'

services:
  # PostgreSQL Database
  postgres:
    image: postgres:16-alpine
    container_name: orbitex-postgres
    environment:
      POSTGRES_DB: orbitex_development
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
      PGDATA: /var/lib/postgresql/data/pgdata
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./orbitex-clean/db/init.sql:/docker-entrypoint-initdb.d/init.sql
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 10s
      timeout: 5s
      retries: 5

    # Optional: Sidekiq for background jobs
  sidekiq:
    image: orbitex-sidekiq
    container_name: orbitex_sidekiq
    environment:
      RAILS_ENV: development
      DATABASE_URL: postgresql://postgres:password@db:5432/orbitex_development
      REDIS_URL: redis://:password@redis:6379/0
      DATABASE_ADAPTER: postgresql
      DATABASE_HOST: db
      DATABASE_USER: postgres
      DATABASE_PASS: password
      DATABASE_PORT: 5432
      TIMEZONE: UTC
    volumes:
      - .:/home/app
      - sidekiq_bundle:/opt/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    command: bundle exec sidekiq -C orbitex-clean/config/sidekiq.yml
    networks:
      - orbitex-network
  # Optional: Database admin tool
  adminer:
    image: adminer:4.8.1
    ports:
      - "8080:8080"
    environment:
      ADMINER_DEFAULT_SERVER: postgres
      ADMINER_DESIGN: hydra
    depends_on:
      postgres:
        condition: service_healthy
    restart: unless-stopped
    networks:
      - orbitex-network

  # Redis Cache
  redis:
    image: redis:7-alpine
    container_name: orbitex-redis
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

  # InfluxDB for time-series data
  influxdb:
    image: influxdb:2.7
    container_name: orbitex-influxdb
    ports:
      - "8086:8086"
    environment:
      - DOCKER_INFLUXDB_INIT_MODE=setup
      - DOCKER_INFLUXDB_INIT_USERNAME=admin
      - DOCKER_INFLUXDB_INIT_PASSWORD=password123
      - DOCKER_INFLUXDB_INIT_ORG=orbitex
      - DOCKER_INFLUXDB_INIT_BUCKET=orbitex_development
      - DOCKER_INFLUXDB_INIT_ADMIN_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
    volumes:
      - influxdb_data:/var/lib/influxdb2
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8086/health"]
      interval: 30s
      timeout: 10s
      retries: 5

  # Orbisigner Auth Service
  orbisigner:
    build:
      context: ./orbisigner
      dockerfile: Dockerfile
      args:
        RAILS_ENV: development
    container_name: orbitex-orbisigner
    ports:
      - "3330:3330"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3330
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbisigner_development
      - REDIS_URL=redis://redis:6379/0
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbisigner:/home/app
      - orbisigner_bundle:/home/app/vendor/bundle
      - orbisigner_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3330/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 60s

  # Orbitex-Clean Backend
  orbitex-clean:
    build:
      context: ./orbitex-clean
      dockerfile: Dockerfile
    container_name: orbitex-clean
    ports:
      - "3333:3333"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3333
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbitex_development
      - REDIS_URL=redis://redis:6379/1
      - INFLUXDB_URL=http://influxdb:8086
      - INFLUXDB_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
      - INFLUXDB_ORG=orbitex
      - INFLUXDB_BUCKET=orbitex_development
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - ORBISIGNER_URL=http://orbisigner:3330
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
      - MINIMUM_MEMBER_LEVEL_FOR_DEPOSIT=0
      - MINIMUM_MEMBER_LEVEL_FOR_WITHDRAW=0
      - MINIMUM_MEMBER_LEVEL_FOR_TRADING=0
      - ENABLE_ACCOUNT_WITHDRAWAL_API=true
      - RABBITMQ_HOST=rabbitmq
      - RABBITMQ_PORT=5672
      - RABBITMQ_USER=orbitex
      - RABBITMQ_PASSWORD=orbitex123
      - EVENT_API_RABBITMQ_HOST=rabbitmq
      - EVENT_API_RABBITMQ_PORT=5672
      - EVENT_API_RABBITMQ_USERNAME=orbitex
      - EVENT_API_RABBITMQ_PASSWORD=orbitex123
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
      influxdb:
        condition: service_healthy
      rabbitmq:
        condition: service_healthy
      orbisigner:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbitex-clean:/home/app
      - orbitex_bundle:/home/app/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3333/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 90s

  # RabbitMQ Message Broker
  rabbitmq:
    image: rabbitmq:3.12-management
    container_name: orbitex-rabbitmq
    ports:
      - "5672:5672"   # AMQP port
      - "15672:15672" # Management UI
    environment:
      - RABBITMQ_DEFAULT_USER=orbitex
      - RABBITMQ_DEFAULT_PASS=orbitex123
    volumes:
      - rabbitmq_data:/var/lib/rabbitmq
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "rabbitmq-diagnostics", "ping"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 30s


  # Nginx Reverse Proxy (Optional)
  #nginx:
  #  image: nginx:alpine
   # container_name: orbitex-nginx
 #   ports:
  #    - "80:80"
   #   - "443:443"
  #  volumes:
   #   - ./nginx.conf:/etc/nginx/nginx.conf:ro
    #  - ./ssl:/etc/nginx/ssl:ro
  #  depends_on:
   #   - frontend
   #   - orbitex-clean
   #   - orbisigner
   #   - socketeer
   # networks:
   #   - orbitex-network
   # profiles:
   #   - production

volumes:
  postgres_data:
    driver: local
  redis_data:
    driver: local
  influxdb_data:
    driver: local
  rabbitmq_data:
    driver: local
  orbisigner_bundle:
    driver: local
  orbisigner_tmp:
    driver: local
  orbitex_bundle:
    driver: local
  orbitex_tmp:
    driver: local
  sidekiq_bundle:
    driver: local
  sidekiq_tmp:
    driver: local
    

networks:
  orbitex-network:
    driver: bridge
    ipam:
      config:
        - subnet: 172.20.0.0/16

```

Now let me fix the sidekiq service database reference:


```dockercompose
version: '3.8'

services:
  # PostgreSQL Database
  postgres:
    image: postgres:16-alpine
    container_name: orbitex-postgres
    environment:
      POSTGRES_DB: orbitex_development
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
      PGDATA: /var/lib/postgresql/data/pgdata
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./orbitex-clean/db/init.sql:/docker-entrypoint-initdb.d/init.sql
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 10s
      timeout: 5s
      retries: 5

    # Optional: Sidekiq for background jobs
  sidekiq:
    image: orbitex-sidekiq
    container_name: orbitex_sidekiq
    environment:
      RAILS_ENV: development
      DATABASE_URL: postgresql://postgres:password@postgres:5432/orbitex_development
      REDIS_URL: redis://redis:6379/0
      DATABASE_ADAPTER: postgresql
      DATABASE_HOST: postgres
      DATABASE_USER: postgres
      DATABASE_PASS: password
      DATABASE_PORT: 5432
      TIMEZONE: UTC
    volumes:
      - .:/home/app
      - sidekiq_bundle:/opt/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    command: bundle exec sidekiq -C orbitex-clean/config/sidekiq.yml
    networks:
      - orbitex-network
  # Optional: Database admin tool
  adminer:
    image: adminer:4.8.1
    ports:
      - "8080:8080"
    environment:
      ADMINER_DEFAULT_SERVER: postgres
      ADMINER_DESIGN: hydra
    depends_on:
      postgres:
        condition: service_healthy
    restart: unless-stopped
    networks:
      - orbitex-network

  # Redis Cache
  redis:
    image: redis:7-alpine
    container_name: orbitex-redis
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

  # InfluxDB for time-series data
  influxdb:
    image: influxdb:2.7
    container_name: orbitex-influxdb
    ports:
      - "8086:8086"
    environment:
      - DOCKER_INFLUXDB_INIT_MODE=setup
      - DOCKER_INFLUXDB_INIT_USERNAME=admin
      - DOCKER_INFLUXDB_INIT_PASSWORD=password123
      - DOCKER_INFLUXDB_INIT_ORG=orbitex
      - DOCKER_INFLUXDB_INIT_BUCKET=orbitex_development
      - DOCKER_INFLUXDB_INIT_ADMIN_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
    volumes:
      - influxdb_data:/var/lib/influxdb2
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8086/health"]
      interval: 30s
      timeout: 10s
      retries: 5

  # Orbisigner Auth Service
  orbisigner:
    build:
      context: ./orbisigner
      dockerfile: Dockerfile
      args:
        RAILS_ENV: development
    container_name: orbitex-orbisigner
    ports:
      - "3330:3330"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3330
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbisigner_development
      - REDIS_URL=redis://redis:6379/0
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbisigner:/home/app
      - orbisigner_bundle:/home/app/vendor/bundle
      - orbisigner_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3330/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 60s

  # Orbitex-Clean Backend
  orbitex-clean:
    build:
      context: ./orbitex-clean
      dockerfile: Dockerfile
    container_name: orbitex-clean
    ports:
      - "3333:3333"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3333
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbitex_development
      - REDIS_URL=redis://redis:6379/1
      - INFLUXDB_URL=http://influxdb:8086
      - INFLUXDB_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
      - INFLUXDB_ORG=orbitex
      - INFLUXDB_BUCKET=orbitex_development
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - ORBISIGNER_URL=http://orbisigner:3330
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
      - MINIMUM_MEMBER_LEVEL_FOR_DEPOSIT=0
      - MINIMUM_MEMBER_LEVEL_FOR_WITHDRAW=0
      - MINIMUM_MEMBER_LEVEL_FOR_TRADING=0
      - ENABLE_ACCOUNT_WITHDRAWAL_API=true
      - RABBITMQ_HOST=rabbitmq
      - RABBITMQ_PORT=5672
      - RABBITMQ_USER=orbitex
      - RABBITMQ_PASSWORD=orbitex123
      - EVENT_API_RABBITMQ_HOST=rabbitmq
      - EVENT_API_RABBITMQ_PORT=5672
      - EVENT_API_RABBITMQ_USERNAME=orbitex
      - EVENT_API_RABBITMQ_PASSWORD=orbitex123
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
      influxdb:
        condition: service_healthy
      rabbitmq:
        condition: service_healthy
      orbisigner:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbitex-clean:/home/app
      - orbitex_bundle:/home/app/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3333/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 90s

  # RabbitMQ Message Broker
  rabbitmq:
    image: rabbitmq:3.12-management
    container_name: orbitex-rabbitmq
    ports:
      - "5672:5672"   # AMQP port
      - "15672:15672" # Management UI
    environment:
      - RABBITMQ_DEFAULT_USER=orbitex
      - RABBITMQ_DEFAULT_PASS=orbitex123
    volumes:
      - rabbitmq_data:/var/lib/rabbitmq
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "rabbitmq-diagnostics", "ping"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 30s


  # Nginx Reverse Proxy (Optional)
  #nginx:
  #  image: nginx:alpine
   # container_name: orbitex-nginx
 #   ports:
  #    - "80:80"
   #   - "443:443"
  #  volumes:
   #   - ./nginx.conf:/etc/nginx/nginx.conf:ro
    #  - ./ssl:/etc/nginx/ssl:ro
  #  depends_on:
   #   - frontend
   #   - orbitex-clean
   #   - orbisigner
   #   - socketeer
   # networks:
   #   - orbitex-network
   # profiles:
   #   - production

volumes:
  postgres_data:
    driver: local
  redis_data:
    driver: local
  influxdb_data:
    driver: local
  rabbitmq_data:
    driver: local
  orbisigner_bundle:
    driver: local
  orbisigner_tmp:
    driver: local
  orbitex_bundle:
    driver: local
  orbitex_tmp:
    driver: local
  sidekiq_bundle:
    driver: local
  sidekiq_tmp:
    driver: local
    

networks:
  orbitex-network:
    driver: bridge
    ipam:
      config:
        - subnet: 172.20.0.0/16

```

Now let me add the missing services. First, let me add the socketeer service:


```dockercompose
version: '3.8'

services:
  # PostgreSQL Database
  postgres:
    image: postgres:16-alpine
    container_name: orbitex-postgres
    environment:
      POSTGRES_DB: orbitex_development
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
      PGDATA: /var/lib/postgresql/data/pgdata
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./orbitex-clean/db/init.sql:/docker-entrypoint-initdb.d/init.sql
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 10s
      timeout: 5s
      retries: 5

    # Optional: Sidekiq for background jobs
  sidekiq:
    image: orbitex-sidekiq
    container_name: orbitex_sidekiq
    environment:
      RAILS_ENV: development
      DATABASE_URL: postgresql://postgres:password@postgres:5432/orbitex_development
      REDIS_URL: redis://redis:6379/0
      DATABASE_ADAPTER: postgresql
      DATABASE_HOST: postgres
      DATABASE_USER: postgres
      DATABASE_PASS: password
      DATABASE_PORT: 5432
      TIMEZONE: UTC
    volumes:
      - .:/home/app
      - sidekiq_bundle:/opt/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    command: bundle exec sidekiq -C orbitex-clean/config/sidekiq.yml
    networks:
      - orbitex-network
  # Optional: Database admin tool
  adminer:
    image: adminer:4.8.1
    ports:
      - "8080:8080"
    environment:
      ADMINER_DEFAULT_SERVER: postgres
      ADMINER_DESIGN: hydra
    depends_on:
      postgres:
        condition: service_healthy
    restart: unless-stopped
    networks:
      - orbitex-network

  # Redis Cache
  redis:
    image: redis:7-alpine
    container_name: orbitex-redis
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

  # InfluxDB for time-series data
  influxdb:
    image: influxdb:2.7
    container_name: orbitex-influxdb
    ports:
      - "8086:8086"
    environment:
      - DOCKER_INFLUXDB_INIT_MODE=setup
      - DOCKER_INFLUXDB_INIT_USERNAME=admin
      - DOCKER_INFLUXDB_INIT_PASSWORD=password123
      - DOCKER_INFLUXDB_INIT_ORG=orbitex
      - DOCKER_INFLUXDB_INIT_BUCKET=orbitex_development
      - DOCKER_INFLUXDB_INIT_ADMIN_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
    volumes:
      - influxdb_data:/var/lib/influxdb2
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8086/health"]
      interval: 30s
      timeout: 10s
      retries: 5

  # Orbisigner Auth Service
  orbisigner:
    build:
      context: ./orbisigner
      dockerfile: Dockerfile
      args:
        RAILS_ENV: development
    container_name: orbitex-orbisigner
    ports:
      - "3330:3330"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3330
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbisigner_development
      - REDIS_URL=redis://redis:6379/0
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbisigner:/home/app
      - orbisigner_bundle:/home/app/vendor/bundle
      - orbisigner_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3330/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 60s

  # Orbitex-Clean Backend
  orbitex-clean:
    build:
      context: ./orbitex-clean
      dockerfile: Dockerfile
    container_name: orbitex-clean
    ports:
      - "3333:3333"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3333
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbitex_development
      - REDIS_URL=redis://redis:6379/1
      - INFLUXDB_URL=http://influxdb:8086
      - INFLUXDB_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
      - INFLUXDB_ORG=orbitex
      - INFLUXDB_BUCKET=orbitex_development
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - ORBISIGNER_URL=http://orbisigner:3330
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
      - MINIMUM_MEMBER_LEVEL_FOR_DEPOSIT=0
      - MINIMUM_MEMBER_LEVEL_FOR_WITHDRAW=0
      - MINIMUM_MEMBER_LEVEL_FOR_TRADING=0
      - ENABLE_ACCOUNT_WITHDRAWAL_API=true
      - RABBITMQ_HOST=rabbitmq
      - RABBITMQ_PORT=5672
      - RABBITMQ_USER=orbitex
      - RABBITMQ_PASSWORD=orbitex123
      - EVENT_API_RABBITMQ_HOST=rabbitmq
      - EVENT_API_RABBITMQ_PORT=5672
      - EVENT_API_RABBITMQ_USERNAME=orbitex
      - EVENT_API_RABBITMQ_PASSWORD=orbitex123
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
      influxdb:
        condition: service_healthy
      rabbitmq:
        condition: service_healthy
      orbisigner:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbitex-clean:/home/app
      - orbitex_bundle:/home/app/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3333/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 90s

  # RabbitMQ Message Broker
  rabbitmq:
    image: rabbitmq:3.12-management
    container_name: orbitex-rabbitmq
    ports:
      - "5672:5672"   # AMQP port
      - "15672:15672" # Management UI
    environment:
      - RABBITMQ_DEFAULT_USER=orbitex
      - RABBITMQ_DEFAULT_PASS=orbitex123
    volumes:
      - rabbitmq_data:/var/lib/rabbitmq
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "rabbitmq-diagnostics", "ping"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 30s

  # Socketeer WebSocket Service
  socketeer:
    build:
      context: ./socketeer
      dockerfile: Dockerfile
    container_name: orbitex-socketeer
    ports:
      - "8081:8081"   # WebSocket port
      - "4242:4242"   # Metrics port
    environment:
      - KAIGARA_VAULT_ADDR=http://vault:8200
      - KAIGARA_SCOPES=private
      - KAIGARA_APPLICATION_NAME=socketeer
      - KAIGARA_ENCRYPTION_KEY=your_encryption_key_here
      - RABBITMQ_HOST=rabbitmq
      - RABBITMQ_PORT=5672
      - RABBITMQ_USER=orbitex
      - RABBITMQ_PASSWORD=orbitex123
      - REDIS_HOST=redis
      - REDIS_PORT=6379
      - REDIS_DB=2
      - WEBSOCKET_PORT=8081
      - METRICS_PORT=4242
    depends_on:
      rabbitmq:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:4242/metrics"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 30s


  # Nginx Reverse Proxy (Optional)
  #nginx:
  #  image: nginx:alpine
   # container_name: orbitex-nginx
 #   ports:
  #    - "80:80"
   #   - "443:443"
  #  volumes:
   #   - ./nginx.conf:/etc/nginx/nginx.conf:ro
    #  - ./ssl:/etc/nginx/ssl:ro
  #  depends_on:
   #   - frontend
   #   - orbitex-clean
   #   - orbisigner
   #   - socketeer
   # networks:
   #   - orbitex-network
   # profiles:
   #   - production

volumes:
  postgres_data:
    driver: local
  redis_data:
    driver: local
  influxdb_data:
    driver: local
  rabbitmq_data:
    driver: local
  orbisigner_bundle:
    driver: local
  orbisigner_tmp:
    driver: local
  orbitex_bundle:
    driver: local
  orbitex_tmp:
    driver: local
  sidekiq_bundle:
    driver: local
  sidekiq_tmp:
    driver: local
    

networks:
  orbitex-network:
    driver: bridge
    ipam:
      config:
        - subnet: 172.20.0.0/16

```

Now let me create Dockerfiles for frontend and admin-dashboard, then add them to the docker-compose file:


```dockerfile
# Frontend Dockerfile for Orbitex Exchange
FROM node:18-alpine AS base

# Install dependencies only when needed
FROM base AS deps
RUN apk add --no-cache libc6-compat
WORKDIR /app

# Install dependencies based on the preferred package manager
COPY package.json package-lock.json* ./
RUN npm ci --only=production

# Rebuild the source code only when needed
FROM base AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .

# Build the application
ENV NEXT_TELEMETRY_DISABLED 1
RUN npm run build

# Production image, copy all the files and run next
FROM base AS runner
WORKDIR /app

ENV NODE_ENV production
ENV NEXT_TELEMETRY_DISABLED 1

RUN addgroup --system --gid 1001 nodejs
RUN adduser --system --uid 1001 nextjs

COPY --from=builder /app/public ./public

# Set the correct permission for prerender cache
RUN mkdir .next
RUN chown nextjs:nodejs .next

# Automatically leverage output traces to reduce image size
COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./
COPY --from=builder --chown=nextjs:nodejs /app/.next/static ./.next/static

USER nextjs

EXPOSE 3000

ENV PORT 3000
ENV HOSTNAME "0.0.0.0"

CMD ["node", "server.js"]
```

```dockerfile
# Admin Dashboard Dockerfile for Orbitex Exchange
FROM node:18-alpine AS base

# Install dependencies only when needed
FROM base AS deps
RUN apk add --no-cache libc6-compat
WORKDIR /app

# Install dependencies based on the preferred package manager
COPY package.json pnpm-lock.yaml* ./
RUN npm install -g pnpm
RUN pnpm install --frozen-lockfile

# Rebuild the source code only when needed
FROM base AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .

# Build the application
ENV NEXT_TELEMETRY_DISABLED 1
RUN npm install -g pnpm
RUN pnpm run build

# Production image, copy all the files and run next
FROM base AS runner
WORKDIR /app

ENV NODE_ENV production
ENV NEXT_TELEMETRY_DISABLED 1

RUN addgroup --system --gid 1001 nodejs
RUN adduser --system --uid 1001 nextjs

COPY --from=builder /app/apps/admin-operations/public ./apps/admin-operations/public

# Set the correct permission for prerender cache
RUN mkdir -p apps/admin-operations/.next
RUN chown nextjs:nodejs apps/admin-operations/.next

# Automatically leverage output traces to reduce image size
COPY --from=builder --chown=nextjs:nodejs /app/apps/admin-operations/.next/standalone ./
COPY --from=builder --chown=nextjs:nodejs /app/apps/admin-operations/.next/static ./apps/admin-operations/.next/static

USER nextjs

EXPOSE 3001

ENV PORT 3001
ENV HOSTNAME "0.0.0.0"

CMD ["node", "apps/admin-operations/server.js"]
```

Now let me add the frontend and admin-dashboard services to the docker-compose file:


```dockercompose
version: '3.8'

services:
  # PostgreSQL Database
  postgres:
    image: postgres:16-alpine
    container_name: orbitex-postgres
    environment:
      POSTGRES_DB: orbitex_development
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
      PGDATA: /var/lib/postgresql/data/pgdata
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./orbitex-clean/db/init.sql:/docker-entrypoint-initdb.d/init.sql
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 10s
      timeout: 5s
      retries: 5

    # Optional: Sidekiq for background jobs
  sidekiq:
    image: orbitex-sidekiq
    container_name: orbitex_sidekiq
    environment:
      RAILS_ENV: development
      DATABASE_URL: postgresql://postgres:password@postgres:5432/orbitex_development
      REDIS_URL: redis://redis:6379/0
      DATABASE_ADAPTER: postgresql
      DATABASE_HOST: postgres
      DATABASE_USER: postgres
      DATABASE_PASS: password
      DATABASE_PORT: 5432
      TIMEZONE: UTC
    volumes:
      - .:/home/app
      - sidekiq_bundle:/opt/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    command: bundle exec sidekiq -C orbitex-clean/config/sidekiq.yml
    networks:
      - orbitex-network
  # Optional: Database admin tool
  adminer:
    image: adminer:4.8.1
    ports:
      - "8080:8080"
    environment:
      ADMINER_DEFAULT_SERVER: postgres
      ADMINER_DESIGN: hydra
    depends_on:
      postgres:
        condition: service_healthy
    restart: unless-stopped
    networks:
      - orbitex-network

  # Redis Cache
  redis:
    image: redis:7-alpine
    container_name: orbitex-redis
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

  # InfluxDB for time-series data
  influxdb:
    image: influxdb:2.7
    container_name: orbitex-influxdb
    ports:
      - "8086:8086"
    environment:
      - DOCKER_INFLUXDB_INIT_MODE=setup
      - DOCKER_INFLUXDB_INIT_USERNAME=admin
      - DOCKER_INFLUXDB_INIT_PASSWORD=password123
      - DOCKER_INFLUXDB_INIT_ORG=orbitex
      - DOCKER_INFLUXDB_INIT_BUCKET=orbitex_development
      - DOCKER_INFLUXDB_INIT_ADMIN_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
    volumes:
      - influxdb_data:/var/lib/influxdb2
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8086/health"]
      interval: 30s
      timeout: 10s
      retries: 5

  # Orbisigner Auth Service
  orbisigner:
    build:
      context: ./orbisigner
      dockerfile: Dockerfile
      args:
        RAILS_ENV: development
    container_name: orbitex-orbisigner
    ports:
      - "3330:3330"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3330
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbisigner_development
      - REDIS_URL=redis://redis:6379/0
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbisigner:/home/app
      - orbisigner_bundle:/home/app/vendor/bundle
      - orbisigner_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3330/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 60s

  # Orbitex-Clean Backend
  orbitex-clean:
    build:
      context: ./orbitex-clean
      dockerfile: Dockerfile
    container_name: orbitex-clean
    ports:
      - "3333:3333"
    environment:
      - RAILS_ENV=development
      - RACK_ENV=development
      - PORT=3333
      - DATABASE_URL=postgresql://postgres:password@postgres:5432/orbitex_development
      - REDIS_URL=redis://redis:6379/1
      - INFLUXDB_URL=http://influxdb:8086
      - INFLUXDB_TOKEN=PWnEnoqXMgBz6bt_VLni_0AKduAe-fWK118EzMi9M0o4gtjJRsBMlK6r0fkhJpN06GZLe7u0HIogROThp1A47w==
      - INFLUXDB_ORG=orbitex
      - INFLUXDB_BUCKET=orbitex_development
      - SECRET_KEY_BASE=your_secret_key_base_here_change_in_production
      - JWT_SECRET=your_jwt_secret_here_change_in_production
      - JWT_ALGORITHM=HS256
      - JWT_ISSUER=orbisigner
      - JWT_AUDIENCE=orbitex
      - ORBISIGNER_URL=http://orbisigner:3330
      - RAILS_LOG_TO_STDOUT=true
      - RAILS_SERVE_STATIC_FILES=true
      - SKIP_DB_HEALTH_CHECK=false
      - SKIP_MIGRATIONS=false
      - MINIMUM_MEMBER_LEVEL_FOR_DEPOSIT=0
      - MINIMUM_MEMBER_LEVEL_FOR_WITHDRAW=0
      - MINIMUM_MEMBER_LEVEL_FOR_TRADING=0
      - ENABLE_ACCOUNT_WITHDRAWAL_API=true
      - RABBITMQ_HOST=rabbitmq
      - RABBITMQ_PORT=5672
      - RABBITMQ_USER=orbitex
      - RABBITMQ_PASSWORD=orbitex123
      - EVENT_API_RABBITMQ_HOST=rabbitmq
      - EVENT_API_RABBITMQ_PORT=5672
      - EVENT_API_RABBITMQ_USERNAME=orbitex
      - EVENT_API_RABBITMQ_PASSWORD=orbitex123
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
      influxdb:
        condition: service_healthy
      rabbitmq:
        condition: service_healthy
      orbisigner:
        condition: service_healthy
    networks:
      - orbitex-network
    volumes:
      - ./orbitex-clean:/home/app
      - orbitex_bundle:/home/app/vendor/bundle
      - orbitex_tmp:/home/app/tmp
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3333/health"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 90s

  # RabbitMQ Message Broker
  rabbitmq:
    image: rabbitmq:3.12-management
    container_name: orbitex-rabbitmq
    ports:
      - "5672:5672"   # AMQP port
      - "15672:15672" # Management UI
    environment:
      - RABBITMQ_DEFAULT_USER=orbitex
      - RABBITMQ_DEFAULT_PASS=orbitex123
    volumes:
      - rabbitmq_data:/var/lib/rabbitmq
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "rabbitmq-diagnostics", "ping"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 30s

  # Socketeer WebSocket Service
  socketeer:
    build:
      context: ./socketeer
      dockerfile: Dockerfile
    container_name: orbitex-socketeer
    ports:
      - "8081:8081"   # WebSocket port
      - "4242:4242"   # Metrics port
    environment:
      - KAIGARA_VAULT_ADDR=http://vault:8200
      - KAIGARA_SCOPES=private
      - KAIGARA_APPLICATION_NAME=socketeer
      - KAIGARA_ENCRYPTION_KEY=your_encryption_key_here
      - RABBITMQ_HOST=rabbitmq
      - RABBITMQ_PORT=5672
      - RABBITMQ_USER=orbitex
      - RABBITMQ_PASSWORD=orbitex123
      - REDIS_HOST=redis
      - REDIS_PORT=6379
      - REDIS_DB=2
      - WEBSOCKET_PORT=8081
      - METRICS_PORT=4242
    depends_on:
      rabbitmq:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:4242/metrics"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 30s

  # Frontend Application
  frontend:
    build:
      context: ./frontend
      dockerfile: Dockerfile
    container_name: orbitex-frontend
    ports:
      - "3000:3000"
    environment:
      - NODE_ENV=production
      - NEXT_PUBLIC_API_URL=http://localhost:3333
      - NEXT_PUBLIC_WS_URL=ws://localhost:8081
      - NEXT_PUBLIC_AUTH_URL=http://localhost:3330
      - NEXT_PUBLIC_ADMIN_URL=http://localhost:3001
    depends_on:
      orbitex-clean:
        condition: service_healthy
      socketeer:
        condition: service_healthy
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3000"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 60s

  # Admin Dashboard
  admin-dashboard:
    build:
      context: ./admin-dashboard
      dockerfile: Dockerfile
    container_name: orbitex-admin-dashboard
    ports:
      - "3001:3001"
    environment:
      - NODE_ENV=production
      - NEXT_PUBLIC_API_URL=http://localhost:3333
      - NEXT_PUBLIC_WS_URL=ws://localhost:8081
      - NEXT_PUBLIC_AUTH_URL=http://localhost:3330
      - NEXT_PUBLIC_FRONTEND_URL=http://localhost:3000
    depends_on:
      orbitex-clean:
        condition: service_healthy
      socketeer:
        condition: service_healthy
    networks:
      - orbitex-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3001"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 60s

  # Nginx Reverse Proxy (Optional)
  #nginx:
  #  image: nginx:alpine
   # container_name: orbitex-nginx
 #   ports:
  #    - "80:80"
   #   - "443:443"
  #  volumes:
   #   - ./nginx.conf:/etc/nginx/nginx.conf:ro
    #  - ./ssl:/etc/nginx/ssl:ro
  #  depends_on:
   #   - frontend
   #   - orbitex-clean
   #   - orbisigner
   #   - socketeer
   # networks:
   #   - orbitex-network
   # profiles:
   #   - production

volumes:
  postgres_data:
    driver: local
  redis_data:
    driver: local
  influxdb_data:
    driver: local
  rabbitmq_data:
    driver: local
  orbisigner_bundle:
    driver: local
  orbisigner_tmp:
    driver: local
  orbitex_bundle:
    driver: local
  orbitex_tmp:
    driver: local
  sidekiq_bundle:
    driver: local
  sidekiq_tmp:
    driver: local
    

networks:
  orbitex-network:
    driver: bridge
    ipam:
      config:
        - subnet: 172.20.0.0/16

```

Now let me update the docker-deploy.sh script to include the new services:


```shellscript
#!/bin/bash

# Docker Deployment Script for Orbitex Exchange
# This script builds and deploys all services using Docker Compose

set -e

echo "🚀 Orbitex Exchange Docker Deployment Script"
echo "============================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Docker and Docker Compose are installed
check_dependencies() {
    print_status "Checking dependencies..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker is not installed. Please install Docker first."
        exit 1
    fi
    
    if ! docker compose version &> /dev/null; then
        print_error "Docker Compose is not installed. Please install Docker Compose first."
        exit 1
    fi
    
    print_success "Dependencies check passed"
}

# Stop and remove existing containers
cleanup() {
    print_status "Cleaning up existing containers..."
    docker compose -f docker-compose.full.yml down --remove-orphans || true
    docker system prune -f || true
    print_success "Cleanup completed"
}

# Build Docker images
build_images() {
    print_status "Building Docker images..."
    
    # Build Orbisigner
    print_status "Building Orbisigner image..."
    docker compose -f docker-compose.full.yml build orbisigner
    
    # Build Orbitex-Clean
    print_status "Building Orbitex-Clean image..."
    docker compose -f docker-compose.full.yml build orbitex-clean
    
    # Build Socketeer
    print_status "Building Socketeer image..."
    docker compose -f docker-compose.full.yml build socketeer
    
    # Build Frontend
    print_status "Building Frontend image..."
    docker compose -f docker-compose.full.yml build frontend
    
    # Build Admin Dashboard
    print_status "Building Admin Dashboard image..."
    docker compose -f docker-compose.full.yml build admin-dashboard
    
    print_success "All images built successfully"
}

# Start services
start_services() {
    print_status "Starting services..."
    
    # Start infrastructure services first
    print_status "Starting infrastructure services (PostgreSQL, Redis, InfluxDB)..."
    docker compose -f docker-compose.full.yml up -d postgres redis influxdb
    
    # Wait for infrastructure to be ready
    print_status "Waiting for infrastructure services to be ready..."
    sleep 30
    
    # Start Orbisigner
    print_status "Starting Orbisigner auth service..."
    docker compose -f docker-compose.full.yml up -d orbisigner
    
    # Wait for Orbisigner to be ready
    print_status "Waiting for Orbisigner to be ready..."
    sleep 30
    
    # Start Orbitex-Clean
    print_status "Starting Orbitex-Clean backend..."
    docker compose -f docker-compose.full.yml up -d orbitex-clean
    
    # Wait for Orbitex-Clean to be ready
    print_status "Waiting for Orbitex-Clean to be ready..."
    sleep 30
    
    # Start Frontend
    print_status "Starting Frontend application..."
    docker compose -f docker-compose.full.yml up -d frontend
    
    print_success "All services started successfully"
}

# Check service health
check_health() {
    print_status "Checking service health..."
    
    # Check PostgreSQL
    if docker compose -f docker-compose.full.yml exec -T postgres pg_isready -U postgres; then
        print_success "PostgreSQL is healthy"
    else
        print_error "PostgreSQL is not healthy"
    fi
    
    # Check Redis
    if docker compose -f docker-compose.full.yml exec -T redis redis-cli ping | grep -q PONG; then
        print_success "Redis is healthy"
    else
        print_error "Redis is not healthy"
    fi
    
    # Check Orbisigner
    if curl -f http://localhost:3330/health &> /dev/null; then
        print_success "Orbisigner is healthy"
    else
        print_warning "Orbisigner health check failed (may still be starting)"
    fi
    
    # Check Orbitex-Clean
    if curl -f http://localhost:3333/health &> /dev/null; then
        print_success "Orbitex-Clean is healthy"
    else
        print_warning "Orbitex-Clean health check failed (may still be starting)"
    fi
    
    # Check Frontend
    if curl -f http://localhost:3000 &> /dev/null; then
        print_success "Frontend is healthy"
    else
        print_warning "Frontend health check failed (may still be starting)"
    fi
}

# Setup databases
setup_databases() {
    print_status "Setting up databases..."
    
    # Wait for services to be fully ready
    sleep 60
    
    # Create Orbisigner database
    print_status "Creating Orbisigner database..."
    docker compose -f docker-compose.full.yml exec -T postgres createdb -U postgres orbisigner_development || print_warning "Orbisigner database may already exist"
    
    # Run Orbisigner migrations
    print_status "Running Orbisigner migrations..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:migrate || print_warning "Orbisigner migrations may have failed"
    
    # Seed Orbisigner admin user
    print_status "Seeding Orbisigner admin user..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:seed || print_warning "Orbisigner seeding may have failed"
    
    # Run Orbitex-Clean migrations
    print_status "Running Orbitex-Clean migrations..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails db:migrate || print_warning "Orbitex-Clean migrations may have failed"
    
    # Seed Orbitex-Clean demo data
    print_status "Seeding Orbitex-Clean demo data..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails runner /home/app/final_seed.rb || print_warning "Orbitex-Clean seeding may have failed"
    
    print_success "Database setup completed"
}

# Show service URLs
show_urls() {
    print_success "Deployment completed! Services are available at:"
    echo ""
    echo "🌐 Frontend:           http://localhost:3000"
    echo "🔐 Orbisigner Auth:    http://localhost:3330"
    echo "⚡ Orbitex-Clean API:  http://localhost:3333"
    echo "🗄️  PostgreSQL:        localhost:5432"
    echo "🔴 Redis:             localhost:6379"
    echo "📊 InfluxDB:          http://localhost:8086"
    echo "🐰 RabbitMQ:          localhost:5672 (AMQP)"
    echo "🌐 Socketeer WS:      ws://localhost:8081"
    echo ""
    echo "📋 Health Checks:"
    echo "   - Orbisigner:      http://localhost:3330/health"
    echo "   - Orbitex-Clean:   http://localhost:3333/health"
    echo "   - InfluxDB:        http://localhost:8086/health"
    echo "   - RabbitMQ:        http://localhost:15672 (Management UI)"
    echo "   - Socketeer:       http://localhost:4242/metrics"
    echo ""
    echo "🔑 Demo Account Credentials:"
    echo "   - Admin:           admin@demo.orbitex.com / Admin123!@#\$%^&*()"
    echo "   - Trader:          trader@demo.orbitex.com / Trader123!@#\$%^&*()"
    echo "   - User:            user@demo.orbitex.com / User123!@#\$%^&*()"
    echo "   - PostgreSQL:      postgres/password"
    echo "   - InfluxDB:        admin/password123"
    echo "   - RabbitMQ:        orbitex/orbitex123"
    echo ""
    echo "📊 To view logs: docker compose -f docker-compose.full.yml logs -f [service_name]"
    echo "🛑 To stop all:  docker compose -f docker-compose.full.yml down"
}

# Main deployment function
main() {
    case "${1:-deploy}" in
        "deploy")
            check_dependencies
            cleanup
            build_images
            start_services
            setup_databases
            check_health
            show_urls
            ;;
        "build")
            check_dependencies
            build_images
            ;;
        "start")
            start_services
            ;;
        "stop")
            docker compose -f docker-compose.full.yml down
            ;;
        "restart")
            docker compose -f docker-compose.full.yml restart
            ;;
        "logs")
            docker compose -f docker-compose.full.yml logs -f "${2:-}"
            ;;
        "health")
            check_health
            ;;
        "clean")
            cleanup
            ;;
        *)
            echo "Usage: $0 {deploy|build|start|stop|restart|logs|health|clean}"
            echo ""
            echo "Commands:"
            echo "  deploy   - Full deployment (build, start, setup)"
            echo "  build    - Build Docker images only"
            echo "  start    - Start services only"
            echo "  stop     - Stop all services"
            echo "  restart  - Restart all services"
            echo "  logs     - Show logs (optionally specify service name)"
            echo "  health   - Check service health"
            echo "  clean    - Clean up containers and images"
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"

```

```shellscript
#!/bin/bash

# Docker Deployment Script for Orbitex Exchange
# This script builds and deploys all services using Docker Compose

set -e

echo "🚀 Orbitex Exchange Docker Deployment Script"
echo "============================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Docker and Docker Compose are installed
check_dependencies() {
    print_status "Checking dependencies..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker is not installed. Please install Docker first."
        exit 1
    fi
    
    if ! docker compose version &> /dev/null; then
        print_error "Docker Compose is not installed. Please install Docker Compose first."
        exit 1
    fi
    
    print_success "Dependencies check passed"
}

# Stop and remove existing containers
cleanup() {
    print_status "Cleaning up existing containers..."
    docker compose -f docker-compose.full.yml down --remove-orphans || true
    docker system prune -f || true
    print_success "Cleanup completed"
}

# Build Docker images
build_images() {
    print_status "Building Docker images..."
    
    # Build Orbisigner
    print_status "Building Orbisigner image..."
    docker compose -f docker-compose.full.yml build orbisigner
    
    # Build Orbitex-Clean
    print_status "Building Orbitex-Clean image..."
    docker compose -f docker-compose.full.yml build orbitex-clean
    
    # Build Socketeer
    print_status "Building Socketeer image..."
    docker compose -f docker-compose.full.yml build socketeer
    
    # Build Frontend
    print_status "Building Frontend image..."
    docker compose -f docker-compose.full.yml build frontend
    
    # Build Admin Dashboard
    print_status "Building Admin Dashboard image..."
    docker compose -f docker-compose.full.yml build admin-dashboard
    
    print_success "All images built successfully"
}

# Start services
start_services() {
    print_status "Starting services..."
    
    # Start infrastructure services first
    print_status "Starting infrastructure services (PostgreSQL, Redis, InfluxDB)..."
    docker compose -f docker-compose.full.yml up -d postgres redis influxdb
    
    # Wait for infrastructure to be ready
    print_status "Waiting for infrastructure services to be ready..."
    sleep 30
    
    # Start Orbisigner
    print_status "Starting Orbisigner auth service..."
    docker compose -f docker-compose.full.yml up -d orbisigner
    
    # Wait for Orbisigner to be ready
    print_status "Waiting for Orbisigner to be ready..."
    sleep 30
    
    # Start Orbitex-Clean
    print_status "Starting Orbitex-Clean backend..."
    docker compose -f docker-compose.full.yml up -d orbitex-clean
    
    # Wait for Orbitex-Clean to be ready
    print_status "Waiting for Orbitex-Clean to be ready..."
    sleep 30
    
    # Start Socketeer
    print_status "Starting Socketeer WebSocket service..."
    docker compose -f docker-compose.full.yml up -d socketeer
    
    # Wait for Socketeer to be ready
    print_status "Waiting for Socketeer to be ready..."
    sleep 30
    
    # Start Frontend
    print_status "Starting Frontend application..."
    docker compose -f docker-compose.full.yml up -d frontend
    
    # Start Admin Dashboard
    print_status "Starting Admin Dashboard..."
    docker compose -f docker-compose.full.yml up -d admin-dashboard
    
    print_success "All services started successfully"
}

# Check service health
check_health() {
    print_status "Checking service health..."
    
    # Check PostgreSQL
    if docker compose -f docker-compose.full.yml exec -T postgres pg_isready -U postgres; then
        print_success "PostgreSQL is healthy"
    else
        print_error "PostgreSQL is not healthy"
    fi
    
    # Check Redis
    if docker compose -f docker-compose.full.yml exec -T redis redis-cli ping | grep -q PONG; then
        print_success "Redis is healthy"
    else
        print_error "Redis is not healthy"
    fi
    
    # Check Orbisigner
    if curl -f http://localhost:3330/health &> /dev/null; then
        print_success "Orbisigner is healthy"
    else
        print_warning "Orbisigner health check failed (may still be starting)"
    fi
    
    # Check Orbitex-Clean
    if curl -f http://localhost:3333/health &> /dev/null; then
        print_success "Orbitex-Clean is healthy"
    else
        print_warning "Orbitex-Clean health check failed (may still be starting)"
    fi
    
    # Check Frontend
    if curl -f http://localhost:3000 &> /dev/null; then
        print_success "Frontend is healthy"
    else
        print_warning "Frontend health check failed (may still be starting)"
    fi
}

# Setup databases
setup_databases() {
    print_status "Setting up databases..."
    
    # Wait for services to be fully ready
    sleep 60
    
    # Create Orbisigner database
    print_status "Creating Orbisigner database..."
    docker compose -f docker-compose.full.yml exec -T postgres createdb -U postgres orbisigner_development || print_warning "Orbisigner database may already exist"
    
    # Run Orbisigner migrations
    print_status "Running Orbisigner migrations..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:migrate || print_warning "Orbisigner migrations may have failed"
    
    # Seed Orbisigner admin user
    print_status "Seeding Orbisigner admin user..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:seed || print_warning "Orbisigner seeding may have failed"
    
    # Run Orbitex-Clean migrations
    print_status "Running Orbitex-Clean migrations..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails db:migrate || print_warning "Orbitex-Clean migrations may have failed"
    
    # Seed Orbitex-Clean demo data
    print_status "Seeding Orbitex-Clean demo data..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails runner /home/app/final_seed.rb || print_warning "Orbitex-Clean seeding may have failed"
    
    print_success "Database setup completed"
}

# Show service URLs
show_urls() {
    print_success "Deployment completed! Services are available at:"
    echo ""
    echo "🌐 Frontend:           http://localhost:3000"
    echo "🔐 Orbisigner Auth:    http://localhost:3330"
    echo "⚡ Orbitex-Clean API:  http://localhost:3333"
    echo "🗄️  PostgreSQL:        localhost:5432"
    echo "🔴 Redis:             localhost:6379"
    echo "📊 InfluxDB:          http://localhost:8086"
    echo "🐰 RabbitMQ:          localhost:5672 (AMQP)"
    echo "🌐 Socketeer WS:      ws://localhost:8081"
    echo ""
    echo "📋 Health Checks:"
    echo "   - Orbisigner:      http://localhost:3330/health"
    echo "   - Orbitex-Clean:   http://localhost:3333/health"
    echo "   - InfluxDB:        http://localhost:8086/health"
    echo "   - RabbitMQ:        http://localhost:15672 (Management UI)"
    echo "   - Socketeer:       http://localhost:4242/metrics"
    echo ""
    echo "🔑 Demo Account Credentials:"
    echo "   - Admin:           admin@demo.orbitex.com / Admin123!@#\$%^&*()"
    echo "   - Trader:          trader@demo.orbitex.com / Trader123!@#\$%^&*()"
    echo "   - User:            user@demo.orbitex.com / User123!@#\$%^&*()"
    echo "   - PostgreSQL:      postgres/password"
    echo "   - InfluxDB:        admin/password123"
    echo "   - RabbitMQ:        orbitex/orbitex123"
    echo ""
    echo "📊 To view logs: docker compose -f docker-compose.full.yml logs -f [service_name]"
    echo "🛑 To stop all:  docker compose -f docker-compose.full.yml down"
}

# Main deployment function
main() {
    case "${1:-deploy}" in
        "deploy")
            check_dependencies
            cleanup
            build_images
            start_services
            setup_databases
            check_health
            show_urls
            ;;
        "build")
            check_dependencies
            build_images
            ;;
        "start")
            start_services
            ;;
        "stop")
            docker compose -f docker-compose.full.yml down
            ;;
        "restart")
            docker compose -f docker-compose.full.yml restart
            ;;
        "logs")
            docker compose -f docker-compose.full.yml logs -f "${2:-}"
            ;;
        "health")
            check_health
            ;;
        "clean")
            cleanup
            ;;
        *)
            echo "Usage: $0 {deploy|build|start|stop|restart|logs|health|clean}"
            echo ""
            echo "Commands:"
            echo "  deploy   - Full deployment (build, start, setup)"
            echo "  build    - Build Docker images only"
            echo "  start    - Start services only"
            echo "  stop     - Stop all services"
            echo "  restart  - Restart all services"
            echo "  logs     - Show logs (optionally specify service name)"
            echo "  health   - Check service health"
            echo "  clean    - Clean up containers and images"
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"

```

```shellscript
#!/bin/bash

# Docker Deployment Script for Orbitex Exchange
# This script builds and deploys all services using Docker Compose

set -e

echo "🚀 Orbitex Exchange Docker Deployment Script"
echo "============================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Docker and Docker Compose are installed
check_dependencies() {
    print_status "Checking dependencies..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker is not installed. Please install Docker first."
        exit 1
    fi
    
    if ! docker compose version &> /dev/null; then
        print_error "Docker Compose is not installed. Please install Docker Compose first."
        exit 1
    fi
    
    print_success "Dependencies check passed"
}

# Stop and remove existing containers
cleanup() {
    print_status "Cleaning up existing containers..."
    docker compose -f docker-compose.full.yml down --remove-orphans || true
    docker system prune -f || true
    print_success "Cleanup completed"
}

# Build Docker images
build_images() {
    print_status "Building Docker images..."
    
    # Build Orbisigner
    print_status "Building Orbisigner image..."
    docker compose -f docker-compose.full.yml build orbisigner
    
    # Build Orbitex-Clean
    print_status "Building Orbitex-Clean image..."
    docker compose -f docker-compose.full.yml build orbitex-clean
    
    # Build Socketeer
    print_status "Building Socketeer image..."
    docker compose -f docker-compose.full.yml build socketeer
    
    # Build Frontend
    print_status "Building Frontend image..."
    docker compose -f docker-compose.full.yml build frontend
    
    # Build Admin Dashboard
    print_status "Building Admin Dashboard image..."
    docker compose -f docker-compose.full.yml build admin-dashboard
    
    print_success "All images built successfully"
}

# Start services
start_services() {
    print_status "Starting services..."
    
    # Start infrastructure services first
    print_status "Starting infrastructure services (PostgreSQL, Redis, InfluxDB)..."
    docker compose -f docker-compose.full.yml up -d postgres redis influxdb
    
    # Wait for infrastructure to be ready
    print_status "Waiting for infrastructure services to be ready..."
    sleep 30
    
    # Start Orbisigner
    print_status "Starting Orbisigner auth service..."
    docker compose -f docker-compose.full.yml up -d orbisigner
    
    # Wait for Orbisigner to be ready
    print_status "Waiting for Orbisigner to be ready..."
    sleep 30
    
    # Start Orbitex-Clean
    print_status "Starting Orbitex-Clean backend..."
    docker compose -f docker-compose.full.yml up -d orbitex-clean
    
    # Wait for Orbitex-Clean to be ready
    print_status "Waiting for Orbitex-Clean to be ready..."
    sleep 30
    
    # Start Socketeer
    print_status "Starting Socketeer WebSocket service..."
    docker compose -f docker-compose.full.yml up -d socketeer
    
    # Wait for Socketeer to be ready
    print_status "Waiting for Socketeer to be ready..."
    sleep 30
    
    # Start Frontend
    print_status "Starting Frontend application..."
    docker compose -f docker-compose.full.yml up -d frontend
    
    # Start Admin Dashboard
    print_status "Starting Admin Dashboard..."
    docker compose -f docker-compose.full.yml up -d admin-dashboard
    
    print_success "All services started successfully"
}

# Check service health
check_health() {
    print_status "Checking service health..."
    
    # Check PostgreSQL
    if docker compose -f docker-compose.full.yml exec -T postgres pg_isready -U postgres; then
        print_success "PostgreSQL is healthy"
    else
        print_error "PostgreSQL is not healthy"
    fi
    
    # Check Redis
    if docker compose -f docker-compose.full.yml exec -T redis redis-cli ping | grep -q PONG; then
        print_success "Redis is healthy"
    else
        print_error "Redis is not healthy"
    fi
    
    # Check Orbisigner
    if curl -f http://localhost:3330/health &> /dev/null; then
        print_success "Orbisigner is healthy"
    else
        print_warning "Orbisigner health check failed (may still be starting)"
    fi
    
    # Check Orbitex-Clean
    if curl -f http://localhost:3333/health &> /dev/null; then
        print_success "Orbitex-Clean is healthy"
    else
        print_warning "Orbitex-Clean health check failed (may still be starting)"
    fi
    
    # Check Socketeer
    if curl -f http://localhost:4242/metrics &> /dev/null; then
        print_success "Socketeer is healthy"
    else
        print_warning "Socketeer health check failed (may still be starting)"
    fi
    
    # Check Frontend
    if curl -f http://localhost:3000 &> /dev/null; then
        print_success "Frontend is healthy"
    else
        print_warning "Frontend health check failed (may still be starting)"
    fi
    
    # Check Admin Dashboard
    if curl -f http://localhost:3001 &> /dev/null; then
        print_success "Admin Dashboard is healthy"
    else
        print_warning "Admin Dashboard health check failed (may still be starting)"
    fi
}

# Setup databases
setup_databases() {
    print_status "Setting up databases..."
    
    # Wait for services to be fully ready
    sleep 60
    
    # Create Orbisigner database
    print_status "Creating Orbisigner database..."
    docker compose -f docker-compose.full.yml exec -T postgres createdb -U postgres orbisigner_development || print_warning "Orbisigner database may already exist"
    
    # Run Orbisigner migrations
    print_status "Running Orbisigner migrations..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:migrate || print_warning "Orbisigner migrations may have failed"
    
    # Seed Orbisigner admin user
    print_status "Seeding Orbisigner admin user..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:seed || print_warning "Orbisigner seeding may have failed"
    
    # Run Orbitex-Clean migrations
    print_status "Running Orbitex-Clean migrations..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails db:migrate || print_warning "Orbitex-Clean migrations may have failed"
    
    # Seed Orbitex-Clean demo data
    print_status "Seeding Orbitex-Clean demo data..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails runner /home/app/final_seed.rb || print_warning "Orbitex-Clean seeding may have failed"
    
    print_success "Database setup completed"
}

# Show service URLs
show_urls() {
    print_success "Deployment completed! Services are available at:"
    echo ""
    echo "🌐 Frontend:           http://localhost:3000"
    echo "🔐 Orbisigner Auth:    http://localhost:3330"
    echo "⚡ Orbitex-Clean API:  http://localhost:3333"
    echo "🗄️  PostgreSQL:        localhost:5432"
    echo "🔴 Redis:             localhost:6379"
    echo "📊 InfluxDB:          http://localhost:8086"
    echo "🐰 RabbitMQ:          localhost:5672 (AMQP)"
    echo "🌐 Socketeer WS:      ws://localhost:8081"
    echo ""
    echo "📋 Health Checks:"
    echo "   - Orbisigner:      http://localhost:3330/health"
    echo "   - Orbitex-Clean:   http://localhost:3333/health"
    echo "   - InfluxDB:        http://localhost:8086/health"
    echo "   - RabbitMQ:        http://localhost:15672 (Management UI)"
    echo "   - Socketeer:       http://localhost:4242/metrics"
    echo ""
    echo "🔑 Demo Account Credentials:"
    echo "   - Admin:           admin@demo.orbitex.com / Admin123!@#\$%^&*()"
    echo "   - Trader:          trader@demo.orbitex.com / Trader123!@#\$%^&*()"
    echo "   - User:            user@demo.orbitex.com / User123!@#\$%^&*()"
    echo "   - PostgreSQL:      postgres/password"
    echo "   - InfluxDB:        admin/password123"
    echo "   - RabbitMQ:        orbitex/orbitex123"
    echo ""
    echo "📊 To view logs: docker compose -f docker-compose.full.yml logs -f [service_name]"
    echo "🛑 To stop all:  docker compose -f docker-compose.full.yml down"
}

# Main deployment function
main() {
    case "${1:-deploy}" in
        "deploy")
            check_dependencies
            cleanup
            build_images
            start_services
            setup_databases
            check_health
            show_urls
            ;;
        "build")
            check_dependencies
            build_images
            ;;
        "start")
            start_services
            ;;
        "stop")
            docker compose -f docker-compose.full.yml down
            ;;
        "restart")
            docker compose -f docker-compose.full.yml restart
            ;;
        "logs")
            docker compose -f docker-compose.full.yml logs -f "${2:-}"
            ;;
        "health")
            check_health
            ;;
        "clean")
            cleanup
            ;;
        *)
            echo "Usage: $0 {deploy|build|start|stop|restart|logs|health|clean}"
            echo ""
            echo "Commands:"
            echo "  deploy   - Full deployment (build, start, setup)"
            echo "  build    - Build Docker images only"
            echo "  start    - Start services only"
            echo "  stop     - Stop all services"
            echo "  restart  - Restart all services"
            echo "  logs     - Show logs (optionally specify service name)"
            echo "  health   - Check service health"
            echo "  clean    - Clean up containers and images"
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"

```

```shellscript
#!/bin/bash

# Docker Deployment Script for Orbitex Exchange
# This script builds and deploys all services using Docker Compose

set -e

echo "🚀 Orbitex Exchange Docker Deployment Script"
echo "============================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Docker and Docker Compose are installed
check_dependencies() {
    print_status "Checking dependencies..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker is not installed. Please install Docker first."
        exit 1
    fi
    
    if ! docker compose version &> /dev/null; then
        print_error "Docker Compose is not installed. Please install Docker Compose first."
        exit 1
    fi
    
    print_success "Dependencies check passed"
}

# Stop and remove existing containers
cleanup() {
    print_status "Cleaning up existing containers..."
    docker compose -f docker-compose.full.yml down --remove-orphans || true
    docker system prune -f || true
    print_success "Cleanup completed"
}

# Build Docker images
build_images() {
    print_status "Building Docker images..."
    
    # Build Orbisigner
    print_status "Building Orbisigner image..."
    docker compose -f docker-compose.full.yml build orbisigner
    
    # Build Orbitex-Clean
    print_status "Building Orbitex-Clean image..."
    docker compose -f docker-compose.full.yml build orbitex-clean
    
    # Build Socketeer
    print_status "Building Socketeer image..."
    docker compose -f docker-compose.full.yml build socketeer
    
    # Build Frontend
    print_status "Building Frontend image..."
    docker compose -f docker-compose.full.yml build frontend
    
    # Build Admin Dashboard
    print_status "Building Admin Dashboard image..."
    docker compose -f docker-compose.full.yml build admin-dashboard
    
    print_success "All images built successfully"
}

# Start services
start_services() {
    print_status "Starting services..."
    
    # Start infrastructure services first
    print_status "Starting infrastructure services (PostgreSQL, Redis, InfluxDB)..."
    docker compose -f docker-compose.full.yml up -d postgres redis influxdb
    
    # Wait for infrastructure to be ready
    print_status "Waiting for infrastructure services to be ready..."
    sleep 30
    
    # Start Orbisigner
    print_status "Starting Orbisigner auth service..."
    docker compose -f docker-compose.full.yml up -d orbisigner
    
    # Wait for Orbisigner to be ready
    print_status "Waiting for Orbisigner to be ready..."
    sleep 30
    
    # Start Orbitex-Clean
    print_status "Starting Orbitex-Clean backend..."
    docker compose -f docker-compose.full.yml up -d orbitex-clean
    
    # Wait for Orbitex-Clean to be ready
    print_status "Waiting for Orbitex-Clean to be ready..."
    sleep 30
    
    # Start Socketeer
    print_status "Starting Socketeer WebSocket service..."
    docker compose -f docker-compose.full.yml up -d socketeer
    
    # Wait for Socketeer to be ready
    print_status "Waiting for Socketeer to be ready..."
    sleep 30
    
    # Start Frontend
    print_status "Starting Frontend application..."
    docker compose -f docker-compose.full.yml up -d frontend
    
    # Start Admin Dashboard
    print_status "Starting Admin Dashboard..."
    docker compose -f docker-compose.full.yml up -d admin-dashboard
    
    print_success "All services started successfully"
}

# Check service health
check_health() {
    print_status "Checking service health..."
    
    # Check PostgreSQL
    if docker compose -f docker-compose.full.yml exec -T postgres pg_isready -U postgres; then
        print_success "PostgreSQL is healthy"
    else
        print_error "PostgreSQL is not healthy"
    fi
    
    # Check Redis
    if docker compose -f docker-compose.full.yml exec -T redis redis-cli ping | grep -q PONG; then
        print_success "Redis is healthy"
    else
        print_error "Redis is not healthy"
    fi
    
    # Check Orbisigner
    if curl -f http://localhost:3330/health &> /dev/null; then
        print_success "Orbisigner is healthy"
    else
        print_warning "Orbisigner health check failed (may still be starting)"
    fi
    
    # Check Orbitex-Clean
    if curl -f http://localhost:3333/health &> /dev/null; then
        print_success "Orbitex-Clean is healthy"
    else
        print_warning "Orbitex-Clean health check failed (may still be starting)"
    fi
    
    # Check Socketeer
    if curl -f http://localhost:4242/metrics &> /dev/null; then
        print_success "Socketeer is healthy"
    else
        print_warning "Socketeer health check failed (may still be starting)"
    fi
    
    # Check Frontend
    if curl -f http://localhost:3000 &> /dev/null; then
        print_success "Frontend is healthy"
    else
        print_warning "Frontend health check failed (may still be starting)"
    fi
    
    # Check Admin Dashboard
    if curl -f http://localhost:3001 &> /dev/null; then
        print_success "Admin Dashboard is healthy"
    else
        print_warning "Admin Dashboard health check failed (may still be starting)"
    fi
}

# Setup databases
setup_databases() {
    print_status "Setting up databases..."
    
    # Wait for services to be fully ready
    sleep 60
    
    # Create Orbisigner database
    print_status "Creating Orbisigner database..."
    docker compose -f docker-compose.full.yml exec -T postgres createdb -U postgres orbisigner_development || print_warning "Orbisigner database may already exist"
    
    # Run Orbisigner migrations
    print_status "Running Orbisigner migrations..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:migrate || print_warning "Orbisigner migrations may have failed"
    
    # Seed Orbisigner admin user
    print_status "Seeding Orbisigner admin user..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:seed || print_warning "Orbisigner seeding may have failed"
    
    # Run Orbitex-Clean migrations
    print_status "Running Orbitex-Clean migrations..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails db:migrate || print_warning "Orbitex-Clean migrations may have failed"
    
    # Seed Orbitex-Clean demo data
    print_status "Seeding Orbitex-Clean demo data..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails runner /home/app/final_seed.rb || print_warning "Orbitex-Clean seeding may have failed"
    
    print_success "Database setup completed"
}

# Show service URLs
show_urls() {
    print_success "Deployment completed! Services are available at:"
    echo ""
    echo "🌐 Frontend:           http://localhost:3000"
    echo "📊 Admin Dashboard:    http://localhost:3001"
    echo "🔐 Orbisigner Auth:    http://localhost:3330"
    echo "⚡ Orbitex-Clean API:  http://localhost:3333"
    echo "🗄️  PostgreSQL:        localhost:5432"
    echo "🔴 Redis:             localhost:6379"
    echo "📊 InfluxDB:          http://localhost:8086"
    echo "🐰 RabbitMQ:          localhost:5672 (AMQP)"
    echo "🌐 Socketeer WS:      ws://localhost:8081"
    echo ""
    echo "📋 Health Checks:"
    echo "   - Orbisigner:      http://localhost:3330/health"
    echo "   - Orbitex-Clean:   http://localhost:3333/health"
    echo "   - InfluxDB:        http://localhost:8086/health"
    echo "   - RabbitMQ:        http://localhost:15672 (Management UI)"
    echo "   - Socketeer:       http://localhost:4242/metrics"
    echo ""
    echo "🔑 Demo Account Credentials:"
    echo "   - Admin:           admin@demo.orbitex.com / Admin123!@#\$%^&*()"
    echo "   - Trader:          trader@demo.orbitex.com / Trader123!@#\$%^&*()"
    echo "   - User:            user@demo.orbitex.com / User123!@#\$%^&*()"
    echo "   - PostgreSQL:      postgres/password"
    echo "   - InfluxDB:        admin/password123"
    echo "   - RabbitMQ:        orbitex/orbitex123"
    echo ""
    echo "📊 To view logs: docker compose -f docker-compose.full.yml logs -f [service_name]"
    echo "🛑 To stop all:  docker compose -f docker-compose.full.yml down"
}

# Main deployment function
main() {
    case "${1:-deploy}" in
        "deploy")
            check_dependencies
            cleanup
            build_images
            start_services
            setup_databases
            check_health
            show_urls
            ;;
        "build")
            check_dependencies
            build_images
            ;;
        "start")
            start_services
            ;;
        "stop")
            docker compose -f docker-compose.full.yml down
            ;;
        "restart")
            docker compose -f docker-compose.full.yml restart
            ;;
        "logs")
            docker compose -f docker-compose.full.yml logs -f "${2:-}"
            ;;
        "health")
            check_health
            ;;
        "clean")
            cleanup
            ;;
        *)
            echo "Usage: $0 {deploy|build|start|stop|restart|logs|health|clean}"
            echo ""
            echo "Commands:"
            echo "  deploy   - Full deployment (build, start, setup)"
            echo "  build    - Build Docker images only"
            echo "  start    - Start services only"
            echo "  stop     - Stop all services"
            echo "  restart  - Restart all services"
            echo "  logs     - Show logs (optionally specify service name)"
            echo "  health   - Check service health"
            echo "  clean    - Clean up containers and images"
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"

```

```shellscript
#!/bin/bash

# Docker Deployment Script for Orbitex Exchange
# This script builds and deploys all services using Docker Compose

set -e

echo "🚀 Orbitex Exchange Docker Deployment Script"
echo "============================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Docker and Docker Compose are installed
check_dependencies() {
    print_status "Checking dependencies..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker is not installed. Please install Docker first."
        exit 1
    fi
    
    if ! docker compose version &> /dev/null; then
        print_error "Docker Compose is not installed. Please install Docker Compose first."
        exit 1
    fi
    
    print_success "Dependencies check passed"
}

# Stop and remove existing containers
cleanup() {
    print_status "Cleaning up existing containers..."
    docker compose -f docker-compose.full.yml down --remove-orphans || true
    docker system prune -f || true
    print_success "Cleanup completed"
}

# Build Docker images
build_images() {
    print_status "Building Docker images..."
    
    # Build Orbisigner
    print_status "Building Orbisigner image..."
    docker compose -f docker-compose.full.yml build orbisigner
    
    # Build Orbitex-Clean
    print_status "Building Orbitex-Clean image..."
    docker compose -f docker-compose.full.yml build orbitex-clean
    
    # Build Socketeer
    print_status "Building Socketeer image..."
    docker compose -f docker-compose.full.yml build socketeer
    
    # Build Frontend
    print_status "Building Frontend image..."
    docker compose -f docker-compose.full.yml build frontend
    
    # Build Admin Dashboard
    print_status "Building Admin Dashboard image..."
    docker compose -f docker-compose.full.yml build admin-dashboard
    
    print_success "All images built successfully"
}

# Start services
start_services() {
    print_status "Starting services..."
    
    # Start infrastructure services first
    print_status "Starting infrastructure services (PostgreSQL, Redis, InfluxDB)..."
    docker compose -f docker-compose.full.yml up -d postgres redis influxdb
    
    # Wait for infrastructure to be ready
    print_status "Waiting for infrastructure services to be ready..."
    sleep 30
    
    # Start Orbisigner
    print_status "Starting Orbisigner auth service..."
    docker compose -f docker-compose.full.yml up -d orbisigner
    
    # Wait for Orbisigner to be ready
    print_status "Waiting for Orbisigner to be ready..."
    sleep 30
    
    # Start Orbitex-Clean
    print_status "Starting Orbitex-Clean backend..."
    docker compose -f docker-compose.full.yml up -d orbitex-clean
    
    # Wait for Orbitex-Clean to be ready
    print_status "Waiting for Orbitex-Clean to be ready..."
    sleep 30
    
    # Start Socketeer
    print_status "Starting Socketeer WebSocket service..."
    docker compose -f docker-compose.full.yml up -d socketeer
    
    # Wait for Socketeer to be ready
    print_status "Waiting for Socketeer to be ready..."
    sleep 30
    
    # Start Frontend
    print_status "Starting Frontend application..."
    docker compose -f docker-compose.full.yml up -d frontend
    
    # Start Admin Dashboard
    print_status "Starting Admin Dashboard..."
    docker compose -f docker-compose.full.yml up -d admin-dashboard
    
    print_success "All services started successfully"
}

# Check service health
check_health() {
    print_status "Checking service health..."
    
    # Check PostgreSQL
    if docker compose -f docker-compose.full.yml exec -T postgres pg_isready -U postgres; then
        print_success "PostgreSQL is healthy"
    else
        print_error "PostgreSQL is not healthy"
    fi
    
    # Check Redis
    if docker compose -f docker-compose.full.yml exec -T redis redis-cli ping | grep -q PONG; then
        print_success "Redis is healthy"
    else
        print_error "Redis is not healthy"
    fi
    
    # Check Orbisigner
    if curl -f http://localhost:3330/health &> /dev/null; then
        print_success "Orbisigner is healthy"
    else
        print_warning "Orbisigner health check failed (may still be starting)"
    fi
    
    # Check Orbitex-Clean
    if curl -f http://localhost:3333/health &> /dev/null; then
        print_success "Orbitex-Clean is healthy"
    else
        print_warning "Orbitex-Clean health check failed (may still be starting)"
    fi
    
    # Check Socketeer
    if curl -f http://localhost:4242/metrics &> /dev/null; then
        print_success "Socketeer is healthy"
    else
        print_warning "Socketeer health check failed (may still be starting)"
    fi
    
    # Check Frontend
    if curl -f http://localhost:3000 &> /dev/null; then
        print_success "Frontend is healthy"
    else
        print_warning "Frontend health check failed (may still be starting)"
    fi
    
    # Check Admin Dashboard
    if curl -f http://localhost:3001 &> /dev/null; then
        print_success "Admin Dashboard is healthy"
    else
        print_warning "Admin Dashboard health check failed (may still be starting)"
    fi
}

# Setup databases
setup_databases() {
    print_status "Setting up databases..."
    
    # Wait for services to be fully ready
    sleep 60
    
    # Create Orbisigner database
    print_status "Creating Orbisigner database..."
    docker compose -f docker-compose.full.yml exec -T postgres createdb -U postgres orbisigner_development || print_warning "Orbisigner database may already exist"
    
    # Run Orbisigner migrations
    print_status "Running Orbisigner migrations..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:migrate || print_warning "Orbisigner migrations may have failed"
    
    # Seed Orbisigner admin user
    print_status "Seeding Orbisigner admin user..."
    docker compose -f docker-compose.full.yml exec -T orbisigner bundle exec rails db:seed || print_warning "Orbisigner seeding may have failed"
    
    # Run Orbitex-Clean migrations
    print_status "Running Orbitex-Clean migrations..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails db:migrate || print_warning "Orbitex-Clean migrations may have failed"
    
    # Seed Orbitex-Clean demo data
    print_status "Seeding Orbitex-Clean demo data..."
    docker compose -f docker-compose.full.yml exec -T orbitex-clean bundle exec rails runner /home/app/final_seed.rb || print_warning "Orbitex-Clean seeding may have failed"
    
    print_success "Database setup completed"
}

# Show service URLs
show_urls() {
    print_success "Deployment completed! Services are available at:"
    echo ""
    echo "🌐 Frontend:           http://localhost:3000"
    echo "📊 Admin Dashboard:    http://localhost:3001"
    echo "🔐 Orbisigner Auth:    http://localhost:3330"
    echo "⚡ Orbitex-Clean API:  http://localhost:3333"
    echo "🗄️  PostgreSQL:        localhost:5432"
    echo "🔴 Redis:             localhost:6379"
    echo "📊 InfluxDB:          http://localhost:8086"
    echo "🐰 RabbitMQ:          localhost:5672 (AMQP)"
    echo "🌐 Socketeer WS:      ws://localhost:8081"
    echo ""
    echo "📋 Health Checks:"
    echo "   - Frontend:        http://localhost:3000"
    echo "   - Admin Dashboard: http://localhost:3001"
    echo "   - Orbisigner:      http://localhost:3330/health"
    echo "   - Orbitex-Clean:   http://localhost:3333/health"
    echo "   - InfluxDB:        http://localhost:8086/health"
    echo "   - RabbitMQ:        http://localhost:15672 (Management UI)"
    echo "   - Socketeer:       http://localhost:4242/metrics"
    echo ""
    echo "🔑 Demo Account Credentials:"
    echo "   - Admin:           admin@demo.orbitex.com / Admin123!@#\$%^&*()"
    echo "   - Trader:          trader@demo.orbitex.com / Trader123!@#\$%^&*()"
    echo "   - User:            user@demo.orbitex.com / User123!@#\$%^&*()"
    echo "   - PostgreSQL:      postgres/password"
    echo "   - InfluxDB:        admin/password123"
    echo "   - RabbitMQ:        orbitex/orbitex123"
    echo ""
    echo "📊 To view logs: docker compose -f docker-compose.full.yml logs -f [service_name]"
    echo "🛑 To stop all:  docker compose -f docker-compose.full.yml down"
}

# Main deployment function
main() {
    case "${1:-deploy}" in
        "deploy")
            check_dependencies
            cleanup
            build_images
            start_services
            setup_databases
            check_health
            show_urls
            ;;
        "build")
            check_dependencies
            build_images
            ;;
        "start")
            start_services
            ;;
        "stop")
            docker compose -f docker-compose.full.yml down
            ;;
        "restart")
            docker compose -f docker-compose.full.yml restart
            ;;
        "logs")
            docker compose -f docker-compose.full.yml logs -f "${2:-}"
            ;;
        "health")
            check_health
            ;;
        "clean")
            cleanup
            ;;
        *)
            echo "Usage: $0 {deploy|build|start|stop|restart|logs|health|clean}"
            echo ""
            echo "Commands:"
            echo "  deploy   - Full deployment (build, start, setup)"
            echo "  build    - Build Docker images only"
            echo "  start    - Start services only"
            echo "  stop     - Stop all services"
            echo "  restart  - Restart all services"
            echo "  logs     - Show logs (optionally specify service name)"
            echo "  health   - Check service health"
            echo "  clean    - Clean up containers and images"
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"

```

Now let me check for any linting errors in the docker-compose file:


Now let me test the Docker deployment to make sure everything works:


Great! The Docker Compose configuration is valid. Now let me run a quick test to build the images:


There's an issue with the socketeer build. Let me check the socketeer Dockerfile and fix it:


The issue is with the CGO compilation on Alpine. Let me fix the socketeer Dockerfile:


```dockerfile
FROM golang:1.20-alpine AS builder

RUN apk update && apk add --no-cache curl gcc g++ libc-dev musl-dev

ARG KAIGARA_VERSION=v1.0.34
# Install Kaigara
RUN curl -Lso /usr/bin/kaigara https://github.com/openware/kaigara/releases/download/${KAIGARA_VERSION}/kaigara \
  && chmod +x /usr/bin/kaigara

WORKDIR /build
ENV CGO_ENABLED=1 \
  GOOS=linux \
  GOARCH=amd64 \
  CC=gcc \
  CXX=g++

COPY go.mod go.sum ./
RUN go mod download

COPY . .
RUN go build -ldflags="-s -w" ./cmd/socketeer


FROM alpine:3.18

RUN apk add ca-certificates
WORKDIR app
COPY --from=builder /build/socketeer ./
COPY --from=builder /usr/bin/kaigara /usr/bin/kaigara
RUN mkdir -p /app/config

CMD ["./socketeer"]

```

Now let me also update the final stage to include curl for health checks:


```dockerfile
FROM golang:1.20-alpine AS builder

RUN apk update && apk add --no-cache curl gcc g++ libc-dev musl-dev

ARG KAIGARA_VERSION=v1.0.34
# Install Kaigara
RUN curl -Lso /usr/bin/kaigara https://github.com/openware/kaigara/releases/download/${KAIGARA_VERSION}/kaigara \
  && chmod +x /usr/bin/kaigara

WORKDIR /build
ENV CGO_ENABLED=1 \
  GOOS=linux \
  GOARCH=amd64 \
  CC=gcc \
  CXX=g++

COPY go.mod go.sum ./
RUN go mod download

COPY . .
RUN go build -ldflags="-s -w" ./cmd/socketeer


FROM alpine:3.18

RUN apk add --no-cache ca-certificates curl
WORKDIR /app
COPY --from=builder /build/socketeer ./
COPY --from=builder /usr/bin/kaigara /usr/bin/kaigara
RUN mkdir -p /app/config

EXPOSE 8081 4242

CMD ["./socketeer"]

```

Now let me test the socketeer build again:


The issue is still with the CGO compilation. Let me try a different approach by using a different base image or disabling CGO:


```dockerfile
FROM golang:1.20-alpine AS builder

RUN apk update && apk add --no-cache curl

ARG KAIGARA_VERSION=v1.0.34
# Install Kaigara
RUN curl -Lso /usr/bin/kaigara https://github.com/openware/kaigara/releases/download/${KAIGARA_VERSION}/kaigara \
  && chmod +x /usr/bin/kaigara

WORKDIR /build
ENV CGO_ENABLED=0 \
  GOOS=linux \
  GOARCH=amd64

COPY go.mod go.sum ./
RUN go mod download

COPY . .
RUN go build -ldflags="-s -w" ./cmd/socketeer


FROM alpine:3.18

RUN apk add --no-cache ca-certificates curl
WORKDIR /app
COPY --from=builder /build/socketeer ./
COPY --from=builder /usr/bin/kaigara /usr/bin/kaigara
RUN mkdir -p /app/config

EXPOSE 8081 4242

CMD ["./socketeer"]

```

Now let me test the build again:


Excellent! The socketeer build is now working. Let me test the frontend and admin-dashboard builds:


The frontend build is failing because it's missing dependencies. Let me fix the frontend Dockerfile to install all dependencies:


```dockerfile
# Frontend Dockerfile for Orbitex Exchange
FROM node:18-alpine AS base

# Install dependencies only when needed
FROM base AS deps
RUN apk add --no-cache libc6-compat
WORKDIR /app

# Install dependencies based on the preferred package manager
COPY package.json package-lock.json* ./
RUN npm ci

# Rebuild the source code only when needed
FROM base AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .

# Build the application
ENV NEXT_TELEMETRY_DISABLED 1
RUN npm run build

# Production image, copy all the files and run next
FROM base AS runner
WORKDIR /app

ENV NODE_ENV production
ENV NEXT_TELEMETRY_DISABLED 1

RUN addgroup --system --gid 1001 nodejs
RUN adduser --system --uid 1001 nextjs

COPY --from=builder /app/public ./public

# Set the correct permission for prerender cache
RUN mkdir .next
RUN chown nextjs:nodejs .next

# Automatically leverage output traces to reduce image size
COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./
COPY --from=builder --chown=nextjs:nodejs /app/.next/static ./.next/static

USER nextjs

EXPOSE 3000

ENV PORT 3000
ENV HOSTNAME "0.0.0.0"

CMD ["node", "server.js"]

```

Let me also check if there's a package-lock.json file in the frontend directory:


Good, there is a package-lock.json file. Let me also check if there are missing dependencies by looking at the package.json:


The autoprefixer is in devDependencies, but recharts is missing. Let me check if recharts is used in the code:


The issue is that recharts is missing from the dependencies. Let me add it to the package.json:


Let me add recharts to the dependencies:


```json
{
  "name": "orbitex-frontend",
  "version": "3.0.0",
  "private": true,
  "scripts": {
    "dev": "next dev",
    "build": "next build",
    "start": "next start",
    "lint": "next lint",
    "type-check": "tsc --noEmit",
    "test": "jest",
    "test:watch": "jest --watch",
    "test:coverage": "jest --coverage",
    "clean": "rm -rf .next out dist",
    "analyze": "ANALYZE=true npm run build"
  },
  "dependencies": {
    "@hookform/resolvers": "^3.3.4",
    "@radix-ui/react-checkbox": "^1.3.3",
    "@radix-ui/react-icons": "^1.3.0",
    "@radix-ui/react-label": "^2.1.7",
    "@radix-ui/react-select": "^2.0.0",
    "@radix-ui/react-separator": "^1.1.7",
    "@radix-ui/react-slot": "^1.2.3",
    "@radix-ui/react-switch": "^1.2.6",
    "@radix-ui/react-tabs": "^1.1.13",
    "@radix-ui/react-toast": "^1.1.5",
    "@t3-oss/env-nextjs": "^0.9.2",
    "@tailwindcss/forms": "^0.5.7",
    "@tanstack/query-async-storage-persister": "^5.28.4",
    "@tanstack/query-sync-storage-persister": "^5.28.4",
    "@tanstack/react-query": "^5.85.5",
    "@tanstack/react-query-devtools": "^5.85.5",
    "@tanstack/react-query-persist-client": "^5.28.4",
    "@tanstack/react-virtual": "^3.13.12",
    "@types/classnames": "^2.3.0",
    "@vercel/analytics": "^1.5.0",
    "axios": "^1.6.7",
    "class-variance-authority": "^0.7.0",
    "classnames": "^2.5.1",
    "clsx": "^2.1.0",
    "cmdk": "^1.0.0",
    "date-fns": "^3.3.1",
    "framer-motion": "^11.0.8",
    "jose": "^6.1.0",
    "jotai": "^2.6.4",
    "jsonwebtoken": "^9.0.2",
    "jwt-decode": "^4.0.0",
    "lightweight-charts": "^4.1.3",
    "lightweight-charts-react-wrapper": "^2.1.1",
    "lucide-react": "^0.344.0",
    "next": "15.4.6",
    "next-themes": "^0.2.1",
    "react": "^18.3.1",
    "react-dom": "^18.3.1",
    "react-hook-form": "^7.50.1",
    "react-hot-toast": "^2.4.1",
    "react-intl": "^6.6.2",
    "react-resizable-panels": "^2.0.12",
    "react-ts-tradingview-widgets": "^1.2.8",
    "recharts": "^2.8.0",
    "socket.io-client": "^4.8.1",
    "sonner": "^1.4.3",
    "tailwind-merge": "^2.2.1",
    "tailwindcss-animate": "^1.0.7",
    "ua-parser-js": "^1.0.37",
    "valtio": "^2.1.7",
    "vercel": "^47.0.5",
    "zod": "^3.22.4",
    "zustand": "^5.0.8"
  },
  "devDependencies": {
    "@next/bundle-analyzer": "^15.4.6",
    "@svgr/webpack": "^8.1.0",
    "@testing-library/jest-dom": "^6.4.2",
    "@testing-library/react": "^14.3.1",
    "@testing-library/user-event": "^14.5.2",
    "@types/jest": "^29.5.12",
    "@types/node": "^20.11.24",
    "@types/react": "^18.3.12",
    "@types/react-dom": "^18.3.1",
    "@types/ua-parser-js": "^0.7.39",
    "@typescript-eslint/eslint-plugin": "^7.1.0",
    "@typescript-eslint/parser": "^7.1.0",
    "autoprefixer": "^10.4.18",
    "colors": "^1.4.0",
    "cssnano": "^6.0.3",
    "eslint": "^8.57.0",
    "eslint-config-next": "15.4.6",
    "header-case-normalizer": "^1.0.3",
    "jest": "^29.7.0",
    "jest-environment-jsdom": "^29.7.0",
    "js-combinatorics": "^2.1.2",
    "postcss": "^8.4.35",
    "postcss-preset-env": "^9.4.0",
    "tailwindcss": "^3.4.1",
    "typescript": "^5.4.2",
    "ws": "^8.18.3",
    "yargs": "^18.0.0"
  },
  "engines": {
    "node": ">=18.17.0",
    "npm": ">=9.0.0"
  },
  "browserslist": [
    "defaults",
    "not ie 11",
    "not ie_mob 11"
  ]
}

```

Now let me also fix the frontend Dockerfile to include devDependencies in the build stage:


```dockerfile
# Frontend Dockerfile for Orbitex Exchange
FROM node:18-alpine AS base

# Install dependencies only when needed
FROM base AS deps
RUN apk add --no-cache libc6-compat
WORKDIR /app

# Install dependencies based on the preferred package manager
COPY package.json package-lock.json* ./
RUN npm ci

# Rebuild the source code only when needed
FROM base AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .

# Install dev dependencies for build
RUN npm install

# Build the application
ENV NEXT_TELEMETRY_DISABLED 1
RUN npm run build

# Production image, copy all the files and run next
FROM base AS runner
WORKDIR /app

ENV NODE_ENV production
ENV NEXT_TELEMETRY_DISABLED 1

RUN addgroup --system --gid 1001 nodejs
RUN adduser --system --uid 1001 nextjs

COPY --from=builder /app/public ./public

# Set the correct permission for prerender cache
RUN mkdir .next
RUN chown nextjs:nodejs .next

# Automatically leverage output traces to reduce image size
COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./
COPY --from=builder --chown=nextjs:nodejs /app/.next/static ./.next/static

USER nextjs

EXPOSE 3000

ENV PORT 3000
ENV HOSTNAME "0.0.0.0"

CMD ["node", "server.js"]

```

Now let me test the frontend build again:


The issue is that the package-lock.json is out of sync with the package.json after adding recharts. Let me update the Dockerfile to use npm install instead of npm ci:


```dockerfile
# Frontend Dockerfile for Orbitex Exchange
FROM node:18-alpine AS base

# Install dependencies only when needed
FROM base AS deps
RUN apk add --no-cache libc6-compat
WORKDIR /app

# Install dependencies based on the preferred package manager
COPY package.json package-lock.json* ./
RUN npm install

# Rebuild the source code only when needed
FROM base AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .

# Install dev dependencies for build
RUN npm install

# Build the application
ENV NEXT_TELEMETRY_DISABLED 1
RUN npm run build

# Production image, copy all the files and run next
FROM base AS runner
WORKDIR /app

ENV NODE_ENV production
ENV NEXT_TELEMETRY_DISABLED 1

RUN addgroup --system --gid 1001 nodejs
RUN adduser --system --uid 1001 nextjs

COPY --from=builder /app/public ./public

# Set the correct permission for prerender cache
RUN mkdir .next
RUN chown nextjs:nodejs .next

# Automatically leverage output traces to reduce image size
COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./
COPY --from=builder --chown=nextjs:nodejs /app/.next/static ./.next/static

USER nextjs

EXPOSE 3000

ENV PORT 3000
ENV HOSTNAME "0.0.0.0"

CMD ["node", "server.js"]

```

Now let me test the frontend build again:


The build is still failing due to missing dependencies. Let me add the missing immer dependency:


```json
    "jose": "^6.1.0",
    "jsonwebtoken": "^9.0.2",
    "jwt-decode": "^4.0.0",
    "immer": "^10.0.3",
```

Let me read the current package.json to see the exact format:


```json
{
  "name": "orbitex-frontend",
  "version": "3.0.0",
  "private": true,
  "scripts": {
    "dev": "next dev",
    "build": "next build",
    "start": "next start",
    "lint": "next lint",
    "type-check": "tsc --noEmit",
    "test": "jest",
    "test:watch": "jest --watch",
    "test:coverage": "jest --coverage",
    "clean": "rm -rf .next out dist",
    "analyze": "ANALYZE=true npm run build"
  },
  "dependencies": {
    "@hookform/resolvers": "^3.3.4",
    "@radix-ui/react-checkbox": "^1.3.3",
    "@radix-ui/react-icons": "^1.3.0",
    "@radix-ui/react-label": "^2.1.7",
    "@radix-ui/react-select": "^2.0.0",
    "@radix-ui/react-separator": "^1.1.7",
    "@radix-ui/react-slot": "^1.2.3",
    "@radix-ui/react-switch": "^1.2.6",
    "@radix-ui/react-tabs": "^1.1.13",
    "@radix-ui/react-toast": "^1.1.5",
    "@t3-oss/env-nextjs": "^0.9.2",
    "@tailwindcss/forms": "^0.5.7",
    "@tanstack/query-async-storage-persister": "^5.28.4",
    "@tanstack/query-sync-storage-persister": "^5.28.4",
    "@tanstack/react-query": "^5.85.5",
    "@tanstack/react-query-devtools": "^5.85.5",
    "@tanstack/react-query-persist-client": "^5.28.4",
    "@tanstack/react-virtual": "^3.13.12",
    "@types/classnames": "^2.3.0",
    "@vercel/analytics": "^1.5.0",
    "axios": "^1.6.7",
    "class-variance-authority": "^0.7.0",
    "classnames": "^2.5.1",
    "clsx": "^2.1.0",
    "cmdk": "^1.0.0",
    "date-fns": "^3.3.1",
    "framer-motion": "^11.0.8",
    "jose": "^6.1.0",
    "jotai": "^2.6.4",
    "jsonwebtoken": "^9.0.2",
    "jwt-decode": "^4.0.0",
    "immer": "^10.0.3",
    "lightweight-charts": "^4.1.3",
    "lightweight-charts-react-wrapper": "^2.1.1",
    "lucide-react": "^0.344.0",
    "next": "15.4.6",
    "next-themes": "^0.2.1",
    "react": "^18.3.1",
    "react-dom": "^18.3.1",
    "react-hook-form": "^7.50.1",
    "react-hot-toast": "^2.4.1",
    "react-intl": "^6.6.2",
    "react-resizable-panels": "^2.0.12",
    "react-ts-tradingview-widgets": "^1.2.8",
    "recharts": "^2.8.0",
    "socket.io-client": "^4.8.1",
    "sonner": "^1.4.3",
    "tailwind-merge": "^2.2.1",
    "tailwindcss-animate": "^1.0.7",
    "ua-parser-js": "^1.0.37",
    "valtio": "^2.1.7",
    "vercel": "^47.0.5",
    "zod": "^3.22.4",
    "zustand": "^5.0.8"
  },
  "devDependencies": {
    "@next/bundle-analyzer": "^15.4.6",
    "@svgr/webpack": "^8.1.0",
    "@testing-library/jest-dom": "^6.4.2",
    "@testing-library/react": "^14.3.1",
    "@testing-library/user-event": "^14.5.2",
    "@types/jest": "^29.5.12",
    "@types/node": "^20.11.24",
    "@types/react": "^18.3.12",
    "@types/react-dom": "^18.3.1",
    "@types/ua-parser-js": "^0.7.39",
    "@typescript-eslint/eslint-plugin": "^7.1.0",
    "@typescript-eslint/parser": "^7.1.0",
    "autoprefixer": "^10.4.18",
    "colors": "^1.4.0",
    "cssnano": "^6.0.3",
    "eslint": "^8.57.0",
    "eslint-config-next": "15.4.6",
    "header-case-normalizer": "^1.0.3",
    "jest": "^29.7.0",
    "jest-environment-jsdom": "^29.7.0",
    "js-combinatorics": "^2.1.2",
    "postcss": "^8.4.35",
    "postcss-preset-env": "^9.4.0",
    "tailwindcss": "^3.4.1",
    "typescript": "^5.4.2",
    "ws": "^8.18.3",
    "yargs": "^18.0.0"
  },
  "engines": {
    "node": ">=18.17.0",
    "npm": ">=9.0.0"
  },
  "browserslist": [
    "defaults",
    "not ie 11",
    "not ie_mob 11"
  ]
}

```

Now let me test the frontend build again:


There's a TypeScript error in the revenue page. Let me fix it:


Let me fix the toast variant issue:


```typescriptreact
"use client";

import { useState, useEffect } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { 
  TrendingUp, 
  TrendingDown, 
  DollarSign, 
  Users, 
  Activity,
  BarChart3,
  PieChart,
  RefreshCw,
  Download,
  Settings,
  Target,
  Zap
} from 'lucide-react';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, PieChart as RechartsPieChart, Cell, BarChart, Bar } from 'recharts';
import { useToast } from '@/hooks/use-toast';

interface RevenueData {
  total_revenue: number;
  revenue_growth: number;
  top_revenue_sources: Record<string, number>;
  average_revenue_per_user: number;
  by_type: Record<string, number>;
  by_currency: Record<string, number>;
  trends: {
    daily: Record<string, number>;
    monthly: Record<string, number>;
  };
  premium_services: {
    total_active_subscriptions: number;
    monthly_recurring_revenue: number;
    churn_rate: number;
    average_revenue_per_user: number;
  };
}

export default function RevenueDashboard() {
  const [revenueData, setRevenueData] = useState<RevenueData | null>(null);
  const [loading, setLoading] = useState(true);
  const [dateRange, setDateRange] = useState('30d');
  const { toast } = useToast();

  useEffect(() => {
    fetchRevenueData();
  }, [dateRange]);

  const fetchRevenueData = async () => {
    try {
      setLoading(true);
      const response = await fetch(`/api/admin/revenue?period=${dateRange}`);
      const data = await response.json();
      setRevenueData(data);
    } catch (error) {
      toast({
        title: "Error",
        description: "Failed to fetch revenue data",
      });
    } finally {
      setLoading(false);
    }
  };

  const formatCurrency = (amount: number) => {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: 'USD',
      minimumFractionDigits: 2,
    }).format(amount);
  };

  const formatPercentage = (value: number) => {
    return `${value >= 0 ? '+' : ''}${value.toFixed(2)}%`;
  };

  const COLORS = ['#00ff88', '#00cc6a', '#0099cc', '#ff6b6b', '#4ecdc4', '#45b7d1', '#96ceb4', '#feca57'];

  if (loading) {
    return (
      <div className="min-h-screen bg-[hsl(var(--trading-bg))] p-6">
        <div className="flex items-center justify-center h-64">
          <RefreshCw className="h-8 w-8 animate-spin text-[hsl(var(--trading-accent))]" />
          <span className="ml-2 text-[hsl(var(--trading-text))]">Loading revenue data...</span>
        </div>
      </div>
    );
  }

  if (!revenueData) {
    return (
      <div className="min-h-screen bg-[hsl(var(--trading-bg))] p-6">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-[hsl(var(--trading-text))] mb-4">Revenue Dashboard</h1>
          <p className="text-[hsl(var(--trading-text-muted))]">No revenue data available</p>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-[hsl(var(--trading-bg))] p-6">
      <div className="max-w-7xl mx-auto">
        {/* Header */}
        <div className="flex justify-between items-center mb-8">
          <div>
            <h1 className="text-3xl font-bold text-[hsl(var(--trading-text))]">Revenue Dashboard</h1>
            <p className="text-[hsl(var(--trading-text-muted))] mt-2">
              Comprehensive revenue analytics and optimization insights
            </p>
          </div>
          <div className="flex gap-2">
            <Button
              variant="outline"
              onClick={fetchRevenueData}
              disabled={loading}
            >
              <RefreshCw className={`h-4 w-4 mr-2 ${loading ? 'animate-spin' : ''}`} />
              Refresh
            </Button>
            <Button variant="outline">
              <Download className="h-4 w-4 mr-2" />
              Export
            </Button>
            <Button variant="outline">
              <Settings className="h-4 w-4 mr-2" />
              Settings
            </Button>
          </div>
        </div>

        {/* Key Metrics */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
          <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-[hsl(var(--trading-text-muted))]">
                Total Revenue
              </CardTitle>
              <DollarSign className="h-4 w-4 text-[hsl(var(--trading-accent))]" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-[hsl(var(--trading-text))]">
                {formatCurrency(revenueData.total_revenue)}
              </div>
              <div className="flex items-center text-xs text-[hsl(var(--trading-text-muted))]">
                {revenueData.revenue_growth >= 0 ? (
                  <TrendingUp className="h-3 w-3 mr-1 text-green-500" />
                ) : (
                  <TrendingDown className="h-3 w-3 mr-1 text-red-500" />
                )}
                {formatPercentage(revenueData.revenue_growth)} from last period
              </div>
            </CardContent>
          </Card>

          <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-[hsl(var(--trading-text-muted))]">
                Active Subscriptions
              </CardTitle>
              <Users className="h-4 w-4 text-[hsl(var(--trading-accent))]" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-[hsl(var(--trading-text))]">
                {revenueData.premium_services.total_active_subscriptions.toLocaleString()}
              </div>
              <div className="text-xs text-[hsl(var(--trading-text-muted))]">
                {formatCurrency(revenueData.premium_services.monthly_recurring_revenue)} MRR
              </div>
            </CardContent>
          </Card>

          <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-[hsl(var(--trading-text-muted))]">
                Avg Revenue per User
              </CardTitle>
              <Target className="h-4 w-4 text-[hsl(var(--trading-accent))]" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-[hsl(var(--trading-text))]">
                {formatCurrency(revenueData.average_revenue_per_user)}
              </div>
              <div className="text-xs text-[hsl(var(--trading-text-muted))]">
                Lifetime value per user
              </div>
            </CardContent>
          </Card>

          <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-[hsl(var(--trading-text-muted))]">
                Churn Rate
              </CardTitle>
              <Activity className="h-4 w-4 text-[hsl(var(--trading-accent))]" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-[hsl(var(--trading-text))]">
                {revenueData.premium_services.churn_rate.toFixed(2)}%
              </div>
              <div className="text-xs text-[hsl(var(--trading-text-muted))]">
                Monthly subscription churn
              </div>
            </CardContent>
          </Card>
        </div>

        {/* Detailed Analytics */}
        <Tabs defaultValue="overview" className="space-y-6">
          <TabsList className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
            <TabsTrigger value="overview">Overview</TabsTrigger>
            <TabsTrigger value="revenue-streams">Revenue Streams</TabsTrigger>
            <TabsTrigger value="premium-services">Premium Services</TabsTrigger>
            <TabsTrigger value="optimization">Optimization</TabsTrigger>
          </TabsList>

          <TabsContent value="overview" className="space-y-6">
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
              {/* Revenue Trend Chart */}
              <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
                <CardHeader>
                  <CardTitle className="flex items-center">
                    <BarChart3 className="h-5 w-5 mr-2 text-[hsl(var(--trading-accent))]" />
                    Revenue Trend
                  </CardTitle>
                  <CardDescription>
                    Daily revenue over the last 30 days
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  <ResponsiveContainer width="100%" height={300}>
                    <LineChart data={Object.entries(revenueData.trends.daily).map(([date, value]) => ({ date, value }))}>
                      <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--trading-border))" />
                      <XAxis dataKey="date" stroke="hsl(var(--trading-text-muted))" />
                      <YAxis stroke="hsl(var(--trading-text-muted))" />
                      <Tooltip 
                        contentStyle={{ 
                          backgroundColor: 'hsl(var(--trading-bg-secondary))', 
                          border: '1px solid hsl(var(--trading-border))',
                          borderRadius: '8px'
                        }} 
                      />
                      <Line 
                        type="monotone" 
                        dataKey="value" 
                        stroke="hsl(var(--trading-accent))" 
                        strokeWidth={2}
                        dot={{ fill: 'hsl(var(--trading-accent))' }}
                      />
                    </LineChart>
                  </ResponsiveContainer>
                </CardContent>
              </Card>

              {/* Revenue Sources Pie Chart */}
              <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
                <CardHeader>
                  <CardTitle className="flex items-center">
                    <PieChart className="h-5 w-5 mr-2 text-[hsl(var(--trading-accent))]" />
                    Revenue Sources
                  </CardTitle>
                  <CardDescription>
                    Distribution of revenue by type
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  <ResponsiveContainer width="100%" height={300}>
                    <RechartsPieChart>
                      <Pie
                        data={Object.entries(revenueData.by_type).map(([name, value], index) => ({
                          name,
                          value,
                          color: COLORS[index % COLORS.length]
                        }))}
                        cx="50%"
                        cy="50%"
                        outerRadius={100}
                        dataKey="value"
                        label={({ name, percent }) => `${name} ${(percent * 100).toFixed(1)}%`}
                      >
                        {Object.entries(revenueData.by_type).map((_, index) => (
                          <Cell key={`cell-${index}`} fill={COLORS[index % COLORS.length]} />
                        ))}
                      </Pie>
                      <Tooltip />
                    </RechartsPieChart>
                  </ResponsiveContainer>
                </CardContent>
              </Card>
            </div>
          </TabsContent>

          <TabsContent value="revenue-streams" className="space-y-6">
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
              {Object.entries(revenueData.by_type).map(([type, amount], index) => (
                <Card key={type} className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
                  <CardHeader>
                    <CardTitle className="flex items-center justify-between">
                      <span className="capitalize">{type.replace('_', ' ')}</span>
                      <Badge variant="secondary" style={{ backgroundColor: COLORS[index % COLORS.length] + '20' }}>
                        {((amount / revenueData.total_revenue) * 100).toFixed(1)}%
                      </Badge>
                    </CardTitle>
                  </CardHeader>
                  <CardContent>
                    <div className="text-2xl font-bold text-[hsl(var(--trading-text))]">
                      {formatCurrency(amount)}
                    </div>
                    <div className="text-sm text-[hsl(var(--trading-text-muted))]">
                      Revenue contribution
                    </div>
                  </CardContent>
                </Card>
              ))}
            </div>
          </TabsContent>

          <TabsContent value="premium-services" className="space-y-6">
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
              <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
                <CardHeader>
                  <CardTitle>Premium Service Metrics</CardTitle>
                </CardHeader>
                <CardContent className="space-y-4">
                  <div className="flex justify-between items-center">
                    <span className="text-[hsl(var(--trading-text-muted))]">Active Subscriptions</span>
                    <span className="font-semibold text-[hsl(var(--trading-text))]">
                      {revenueData.premium_services.total_active_subscriptions}
                    </span>
                  </div>
                  <div className="flex justify-between items-center">
                    <span className="text-[hsl(var(--trading-text-muted))]">Monthly Recurring Revenue</span>
                    <span className="font-semibold text-[hsl(var(--trading-text))]">
                      {formatCurrency(revenueData.premium_services.monthly_recurring_revenue)}
                    </span>
                  </div>
                  <div className="flex justify-between items-center">
                    <span className="text-[hsl(var(--trading-text-muted))]">Churn Rate</span>
                    <span className="font-semibold text-[hsl(var(--trading-text))]">
                      {revenueData.premium_services.churn_rate.toFixed(2)}%
                    </span>
                  </div>
                  <div className="flex justify-between items-center">
                    <span className="text-[hsl(var(--trading-text-muted))]">Avg Revenue per User</span>
                    <span className="font-semibold text-[hsl(var(--trading-text))]">
                      {formatCurrency(revenueData.premium_services.average_revenue_per_user)}
                    </span>
                  </div>
                </CardContent>
              </Card>

              <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
                <CardHeader>
                  <CardTitle>Revenue Optimization</CardTitle>
                </CardHeader>
                <CardContent className="space-y-4">
                  <div className="flex items-center space-x-2">
                    <Zap className="h-4 w-4 text-[hsl(var(--trading-accent))]" />
                    <span className="text-sm text-[hsl(var(--trading-text-muted))]">
                      Implement dynamic fee structures
                    </span>
                  </div>
                  <div className="flex items-center space-x-2">
                    <Target className="h-4 w-4 text-[hsl(var(--trading-accent))]" />
                    <span className="text-sm text-[hsl(var(--trading-text-muted))]">
                      Launch premium API services
                    </span>
                  </div>
                  <div className="flex items-center space-x-2">
                    <Activity className="h-4 w-4 text-[hsl(var(--trading-accent))]" />
                    <span className="text-sm text-[hsl(var(--trading-text-muted))]">
                      Add staking services
                    </span>
                  </div>
                </CardContent>
              </Card>
            </div>
          </TabsContent>

          <TabsContent value="optimization" className="space-y-6">
            <Card className="bg-[hsl(var(--trading-bg-secondary))] border-[hsl(var(--trading-border))]">
              <CardHeader>
                <CardTitle>Revenue Optimization Recommendations</CardTitle>
                <CardDescription>
                  AI-powered suggestions to maximize revenue
                </CardDescription>
              </CardHeader>
              <CardContent className="space-y-4">
                <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                  <div className="p-4 border border-[hsl(var(--trading-border))] rounded-lg">
                    <h4 className="font-semibold text-[hsl(var(--trading-text))] mb-2">
                      Implement Tiered Fee Structure
                    </h4>
                    <p className="text-sm text-[hsl(var(--trading-text-muted))] mb-2">
                      Increase revenue by 15-25% with volume-based fees
                    </p>
                    <Badge variant="outline">Low Effort</Badge>
                    <Badge variant="outline" className="ml-2">2-4 weeks</Badge>
                  </div>
                  
                  <div className="p-4 border border-[hsl(var(--trading-border))] rounded-lg">
                    <h4 className="font-semibold text-[hsl(var(--trading-text))] mb-2">
                      Launch Premium API Services
                    </h4>
                    <p className="text-sm text-[hsl(var(--trading-text-muted))] mb-2">
                      Add $50,000+ monthly recurring revenue
                    </p>
                    <Badge variant="outline">Medium Effort</Badge>
                    <Badge variant="outline" className="ml-2">6-8 weeks</Badge>
                  </div>
                  
                  <div className="p-4 border border-[hsl(var(--trading-border))] rounded-lg">
                    <h4 className="font-semibold text-[hsl(var(--trading-text))] mb-2">
                      Add Staking Services
                    </h4>
                    <p className="text-sm text-[hsl(var(--trading-text-muted))] mb-2">
                      Capture 2-5% of staking rewards
                    </p>
                    <Badge variant="outline">High Effort</Badge>
                    <Badge variant="outline" className="ml-2">12-16 weeks</Badge>
                  </div>
                  
                  <div className="p-4 border border-[hsl(var(--trading-border))] rounded-lg">
                    <h4 className="font-semibold text-[hsl(var(--trading-text))] mb-2">
                      Implement Margin Trading
                    </h4>
                    <p className="text-sm text-[hsl(var(--trading-text-muted))] mb-2">
                      Target institutional clients with leverage
                    </p>
                    <Badge variant="outline">High Effort</Badge>
                    <Badge variant="outline" className="ml-2">16-20 weeks</Badge>
                  </div>
                </div>
              </CardContent>
            </Card>
          </TabsContent>
        </Tabs>
      </div>
    </div>
  );
}

```

Now let me test the frontend build again:


