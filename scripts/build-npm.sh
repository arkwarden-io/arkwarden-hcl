#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Builds the WASM module and its Node.js glue into npm/dist.
# Needs the wasm32-unknown-unknown target and wasm-bindgen-cli at the version
# Cargo.toml pins for the wasm-bindgen crate.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked --target wasm32-unknown-unknown
rm -rf npm/dist
wasm-bindgen --target nodejs --no-typescript --remove-name-section --remove-producers-section --out-dir npm/dist --out-name arkwarden_hcl_parser \
  target/wasm32-unknown-unknown/release/arkwarden_hcl_parser.wasm
cp npm/index.d.ts npm/dist/arkwarden_hcl_parser.d.ts
# npm only packs a LICENSE that sits in the package root.
cp LICENSE npm/LICENSE
