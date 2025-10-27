# Build stage
FROM rust:1.83-alpine AS builder

# Install build dependencies
RUN apk add --no-cache musl-dev openssl-dev openssl-libs-static pkgconfig

WORKDIR /build

# Copy manifests first for dependency caching
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
RUN mkdir -p src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Now copy the real source code
COPY src ./src

# Build the application (dependencies are cached)
# Touch main.rs to ensure it rebuilds after dummy
RUN touch src/main.rs && \
    cargo build --release

# Runtime stage
FROM alpine:3.21

# Install runtime dependencies
RUN apk add --no-cache ca-certificates libgcc

# Create non-root user
RUN addgroup -g 1000 teamplayer && \
    adduser -D -u 1000 -G teamplayer teamplayer

WORKDIR /app

# Copy binary from builder
COPY --from=builder /build/target/release/team-player /app/team-player

# Change ownership
RUN chown -R teamplayer:teamplayer /app

USER teamplayer

EXPOSE 8080

ENTRYPOINT ["/app/team-player"]
