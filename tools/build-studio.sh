#!/usr/bin/env bash
set -euo pipefail
rustup target add wasm32-unknown-unknown
mkdir -p page/assets
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib \
  -C opt-level=s -C panic=abort -C link-arg=--max-memory=134217728 \
  -C strip=symbols src/studio_wasm.rs -o page/assets/studio.wasm
node tools/test-studio-wasm.mjs
