# Stage 1: Builder
FROM rust:1.85-slim AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/media_server /usr/local/bin/media_server
COPY migrations ./migrations

RUN mkdir -p /app/storage/uploads /app/storage/thumbnails /app/storage/temp

EXPOSE 3000

CMD ["media_server"]
