# Use Rust official image as base
FROM rustlang/rust:nightly AS builder

# Create app directory
WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src
COPY assets ./assets

# Build the application
RUN cargo build --release

# Production stage
FROM debian:bookworm-slim

# Install ca-certificates for HTTPS requests
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libgit2-1.5 \
    && rm -rf /var/lib/apt/lists/*

# Create app directory
WORKDIR /app

# Copy the binary from builder stage
COPY --from=builder /app/target/release/autoPR ./
COPY --from=builder /app/target/release/autoPR-gui ./

# Copy configuration and assets
COPY config.toml ./
COPY assets ./assets

# Expose port for GUI application (if running in headless mode with X11 forwarding)
EXPOSE 8080

# Set environment variables
ENV RUST_LOG=info

# Run the CLI version by default
ENTRYPOINT ["./autoPR"]
CMD ["--now"]