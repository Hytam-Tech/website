set shell := ["sh", "-cu"]

default: check

fmt:
    cargo fmt --all -- --check

clippy:
    cargo clippy --all-targets -- -D warnings

test:
    cargo test --workspace

wasm-check:
    cargo check -p web-app --target wasm32-unknown-unknown --features hydrate --no-default-features

check: fmt clippy test wasm-check

dev:
    cargo leptos watch

build:
    cargo leptos build --release

run:
    cargo run -p web-server
