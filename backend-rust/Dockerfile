# Multi-stage build for optimized Rust binary
FROM rust:1.75-slim as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Copy Cargo files
COPY Cargo.toml Cargo.lock ./
COPY matching-engine/Cargo.toml matching-engine/
COPY api-gateway/Cargo.toml api-gateway/
COPY order-management/Cargo.toml order-management/
COPY risk-management/Cargo.toml risk-management/
COPY blockchain-service/Cargo.toml blockchain-service/
COPY notification-service/Cargo.toml notification-service/

# Create dummy source files to build dependencies
RUN mkdir -p src matching-engine/src api-gateway/src order-management/src risk-management/src blockchain-service/src notification-service/src
RUN echo "fn main() {}" > src/main.rs
RUN echo "fn main() {}" > matching-engine/src/main.rs
RUN echo "fn main() {}" > api-gateway/src/main.rs
RUN echo "fn main() {}" > order-management/src/main.rs
RUN echo "fn main() {}" > risk-management/src/main.rs
RUN echo "fn main() {}" > blockchain-service/src/main.rs
RUN echo "fn main() {}" > notification-service/src/main.rs

# Build dependencies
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
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r orbitex && useradd -r -g orbitex orbitex

# Set working directory
WORKDIR /app

# Copy binary from builder stage
COPY --from=builder /app/target/release/orbitex-backend /app/orbitex-backend
COPY --from=builder /app/target/release/matching-engine /app/matching-engine
COPY --from=builder /app/target/release/api-gateway /app/api-gateway

# Copy configuration files
COPY config/ /app/config/

# Set ownership
RUN chown -R orbitex:orbitex /app

# Switch to non-root user
USER orbitex

# Expose ports
EXPOSE 3000 8080 9090

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3000/health || exit 1

# Default command
CMD ["./orbitex-backend"]
