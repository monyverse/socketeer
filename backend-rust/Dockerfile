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

# Copy Cargo.toml first
COPY Cargo.toml ./

# Copy matching-engine Cargo.toml
COPY matching-engine/Cargo.toml matching-engine/

# Create dummy source files to build dependencies
RUN mkdir -p src matching-engine/src
RUN echo "fn main() {}" > src/main.rs
RUN echo "fn main() {}" > matching-engine/src/main.rs

# Build dependencies (this will create Cargo.lock if it doesn't exist)
RUN cargo build --release

# Copy actual source code
COPY . .

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libpq5 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN useradd -r -s /bin/false app

# Set working directory
WORKDIR /app

# Copy binary from builder stage
COPY --from=builder /app/target/release/orbitex_backend /app/orbitex_backend

# Copy config files
COPY --from=builder /app/config /app/config

# Change ownership to app user
RUN chown -R app:app /app

# Switch to app user
USER app

# Expose port 8080 (Cloud Run default)
EXPOSE 8080

# Set environment variable for Cloud Run
ENV PORT=8080

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# Run the application
CMD ["./orbitex_backend"]
