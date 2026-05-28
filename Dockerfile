# Build stage
FROM rust:1.95-slim-bookworm AS builder

WORKDIR /usr/src/votex
COPY . .

# Build for release
RUN cargo build --release

# Final runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install CA certificates for secure connections
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

# Copy release binary from builder
COPY --from=builder /usr/src/votex/target/release/votex /app/votex

# Default environment variables
ENV PORT=8080
ENV DATABASE_PATH=/data/poll.db

EXPOSE 8080

CMD ["/app/votex"]
