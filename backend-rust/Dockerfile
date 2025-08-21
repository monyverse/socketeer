# Multi-stage build for optimized Rust binary
FROM rust:1.89.0-slim as builder

# Install build dependencies including make for jemalloc
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    make \
    gcc \
    g++ \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Copy Cargo files for dependency caching
COPY Cargo.toml ./
COPY matching-engine/Cargo.toml matching-engine/

# Create dummy source files to build dependencies
RUN mkdir -p src matching-engine/src && \
    echo "fn main() {}" > src/main.rs && \
    echo "fn main() {}" > matching-engine/src/main.rs

# Build dependencies only (this will create Cargo.lock)
RUN cargo build --release && \
    rm src/main.rs matching-engine/src/main.rs

# Copy actual source code
COPY . .

# Build the application
RUN cargo build --release

# Optional: Strip binary to reduce size
RUN strip /app/target/release/orbitex-backend

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libpq5 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user with specific UID
RUN useradd -r -u 1001 -s /bin/false app

# Set working directory
WORKDIR /app

# Copy binary from builder stage
COPY --from=builder /app/target/release/orbitex-backend /app/orbitex-backend

# Copy configuration files
COPY --from=builder /app/config /app/config

# Set ownership
RUN chown -R app:app /app

# Switch to non-root user
USER app

# Expose port (Cloud Run will override this with PORT env var)
EXPOSE 3000

# Create a startup script for debugging and proper startup
RUN echo '#!/bin/bash\n\
set -e\n\
echo "Starting orbitex-backend..."\n\
echo "Current directory: $(pwd)"\n\
echo "Files in current directory:"\n\
ls -la\n\
echo "Environment variables:"\n\
echo "PORT: $PORT"\n\
echo "RUN_MODE: $RUN_MODE"\n\
echo "DATABASE_URL: ${DATABASE_URL:0:50}..."\n\
echo "REDIS_URL: ${REDIS_URL:0:50}..."\n\
echo "AUTH_SERVICE_URL: $AUTH_SERVICE_URL"\n\
echo "RUST_LOG: $RUST_LOG"\n\
echo "RUST_BACKTRACE: $RUST_BACKTRACE"\n\
echo "Running orbitex-backend..."\n\
exec /app/orbitex-backend\n\
' > /app/start.sh && chmod +x /app/start.sh

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=60s --retries=3 \
    CMD curl -f http://localhost:${PORT:-3000}/health || exit 1

# Run the application with debugging
CMD ["/app/start.sh"]
