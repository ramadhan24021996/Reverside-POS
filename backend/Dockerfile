# Build stage (pinned digest for reproducibility — FINDING-007)
FROM rust:bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d AS builder

WORKDIR /app

# Cache dependencies first
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && echo "" > src/lib.rs
RUN cargo build --release --locked && rm -rf src

# Build actual source
COPY migrations ./migrations
COPY seeds ./seeds
COPY src ./src
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

# Runtime stage
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    wget \
    tzdata \
    && rm -rf /var/lib/apt/lists/*

ENV TZ=Asia/Jakarta
WORKDIR /app

COPY --from=builder /app/target/release/pos-backend /app/pos-backend
COPY --from=builder /app/migrations /app/migrations

RUN useradd -r -s /bin/false appuser && chown -R appuser:appuser /app
USER appuser

EXPOSE 8080
CMD ["/app/pos-backend"]
