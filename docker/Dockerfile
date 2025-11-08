FROM rust:1.75 as builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY config ./config

RUN cargo build --release --target-dir ./target

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/hyperliquid-arbitraj /usr/local/bin/

COPY config /app/config

WORKDIR /app

ENV RUST_LOG=info
ENV BOT_EXCHANGE__PRIVATE_KEY=""

CMD ["hyperliquid-arbitraj"]
