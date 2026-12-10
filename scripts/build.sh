#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Cloudflare Workers Builds provides Node; bootstrap Rust when absent.
if ! command -v cargo >/dev/null 2>&1 || ! command -v rustup >/dev/null 2>&1; then
  export CARGO_HOME="${CARGO_HOME:-$PWD/.build-tools/cargo}"
  export RUSTUP_HOME="${RUSTUP_HOME:-$PWD/.build-tools/rustup}"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/soroban-rustup.sh
  sh /tmp/soroban-rustup.sh -y --profile minimal --default-toolchain 1.85.1 --no-modify-path
  export PATH="$CARGO_HOME/bin:$PATH"
fi
rustup target add wasm32-unknown-unknown
if ! command -v wasm-bindgen >/dev/null 2>&1 || ! wasm-bindgen --version | grep -q '0.2.100$'; then
  cargo install wasm-bindgen-cli --version 0.2.100 --locked
fi
cargo build --locked --release --target wasm32-unknown-unknown
rm -rf dist
mkdir -p dist/pkg
cp public/* dist/
wasm-bindgen --target web --no-typescript --out-dir dist/pkg target/wasm32-unknown-unknown/release/soroban.wasm
