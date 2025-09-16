# RetroView Multi-Stage Docker Build
# Optimized for minimal final image size and security

# ============================================================================
# Build Stage: Rust compilation environment
# ============================================================================
FROM rust:1.75-bookworm as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libasound2-dev \
    build-essential \
    cmake \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user for building
RUN useradd -m -u 1001 builder
USER builder
WORKDIR /home/builder/app

# Copy dependency manifests first for better layer caching
COPY --chown=builder:builder Cargo.toml Cargo.lock ./

# Pre-build dependencies (this layer will be cached unless dependencies change)
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    echo "pub fn main() {}" > src/lib.rs && \
    cargo build --release --no-default-features --features "demo-only,graphics" && \
    rm -rf src

# Copy source code
COPY --chown=builder:builder src ./src/
COPY --chown=builder:builder benches ./benches/
COPY --chown=builder:builder tests ./tests/

# Build the application
RUN cargo build --release --no-default-features --features "demo-only,graphics"

# Strip binary to reduce size
RUN strip target/release/retroview

# ============================================================================
# Runtime Stage: Minimal runtime environment
# ============================================================================
FROM debian:bookworm-slim as runtime

# Install only runtime dependencies
RUN apt-get update && apt-get install -y \
    libasound2 \
    libpulse0 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && apt-get clean

# Create non-root user for runtime
RUN useradd -m -u 1001 retroview

# Copy binary from build stage
COPY --from=builder /home/builder/app/target/release/retroview /usr/local/bin/retroview

# Set up audio group for container audio access
RUN usermod -a -G audio retroview

# Create directories for configuration and data
RUN mkdir -p /home/retroview/.config/retroview && \
    chown -R retroview:retroview /home/retroview

# Switch to non-root user
USER retroview
WORKDIR /home/retroview

# Configure default audio settings for container environment
RUN echo '[audio]' > /home/retroview/.config/retroview/config.toml && \
    echo 'fft_size = 2048' >> /home/retroview/.config/retroview/config.toml && \
    echo '[graphics]' >> /home/retroview/.config/retroview/config.toml && \
    echo 'mode = "console"' >> /home/retroview/.config/retroview/config.toml

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD retroview --version || exit 1

# Metadata
LABEL org.opencontainers.image.title="RetroView Audio Visualizer"
LABEL org.opencontainers.image.description="Jeff Minter-style audio visualizer with FFT analysis and kaleidoscopic displays"
LABEL org.opencontainers.image.version="1.0.0"
LABEL org.opencontainers.image.vendor="RetroView Contributors"
LABEL org.opencontainers.image.licenses="MIT"
LABEL org.opencontainers.image.source="https://github.com/RetroView/RetroView"
LABEL org.opencontainers.image.documentation="https://github.com/RetroView/RetroView/blob/main/README.md"

# Default command - console mode with demo audio
CMD ["retroview", "--input", "demo", "--mode", "spectrum", "--width", "80"]

# ============================================================================
# Development Stage: Full development environment
# ============================================================================
FROM rust:1.75-bookworm as development

# Install development dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libasound2-dev \
    build-essential \
    cmake \
    gdb \
    valgrind \
    strace \
    && rm -rf /var/lib/apt/lists/*

# Install Rust development tools
RUN rustup component add clippy rustfmt rust-analyzer && \
    cargo install cargo-audit cargo-deny cargo-watch

# Create development user
RUN useradd -m -u 1001 -s /bin/bash developer && \
    usermod -a -G audio developer

USER developer
WORKDIR /home/developer/retroview

# Copy source for development
COPY --chown=developer:developer . .

# Pre-build in development mode
RUN cargo build --no-default-features --features "demo-only,graphics"

# Development command - watch for changes
CMD ["cargo", "watch", "-x", "run -- --input demo --mode spectrum"]

# ============================================================================
# CI/CD Stage: Testing and analysis environment
# ============================================================================
FROM rust:1.75-bookworm as ci

# Install CI dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libasound2-dev \
    build-essential \
    cmake \
    && rm -rf /var/lib/apt/lists/*

# Install CI tools
RUN rustup component add clippy rustfmt && \
    cargo install cargo-audit cargo-deny cargo-llvm-cov criterion

WORKDIR /app
COPY . .

# Run CI pipeline
RUN cargo fmt -- --check && \
    cargo clippy --all-targets --no-default-features --features "demo-only,graphics" -- -D warnings && \
    cargo test --no-default-features --features demo-only && \
    cargo audit && \
    cargo deny check

# Generate coverage report
RUN cargo llvm-cov --no-default-features --features demo-only --lcov --output-path lcov.info

CMD ["echo", "CI pipeline completed successfully"]