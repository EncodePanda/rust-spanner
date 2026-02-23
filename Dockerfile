# --- Builder stage ---
FROM rust:1.88 AS builder

WORKDIR /app

# Dependency caching: copy manifests and build a dummy project
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src target/release/deps/rust_spanner*

# Copy real source and rebuild
COPY src ./src
RUN cargo build --release

# --- Runtime stage ---
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/rust-spanner /usr/local/bin/rust-spanner

EXPOSE 3000

CMD ["rust-spanner"]
