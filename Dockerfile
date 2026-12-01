FROM rust:1-bookworm AS chef
WORKDIR /app
RUN rustup target add wasm32-unknown-unknown && \
    cargo install --locked cargo-chef --version 0.1.78 && \
    cargo install --locked cargo-leptos --version 0.3.12

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo leptos build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates curl && \
    rm -rf /var/lib/apt/lists/* && \
    useradd --system --create-home --home-dir /app hytam

WORKDIR /app
COPY --from=builder /app/target/release/web-server /app/hytam-website
COPY --from=builder /app/target/site /app/target/site
COPY data /app/data
COPY assets /app/assets

RUN chown -R hytam:hytam /app
USER hytam

ENV HYTAM_HOST=0.0.0.0 \
    LEPTOS_ENV=PROD \
    LEPTOS_OUTPUT_NAME=hytam-website \
    LEPTOS_SITE_ROOT=target/site \
    LEPTOS_SITE_PKG_DIR=pkg \
    RUST_LOG=web_server=info,tower_http=info

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${HYTAM_PORT:-${PORT:-3000}}/healthz" || exit 1

ENTRYPOINT ["/app/hytam-website"]
