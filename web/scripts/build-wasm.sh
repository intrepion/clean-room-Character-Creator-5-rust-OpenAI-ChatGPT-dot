#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
bindgen=${WASM_BINDGEN:-wasm-bindgen}
test "$("$bindgen" --version)" = 'wasm-bindgen 0.2.130'
cargo build --manifest-path bridge/Cargo.toml --target wasm32-unknown-unknown --release --locked
mkdir -p src/generated
"$bindgen" --target web --remove-name-section --out-dir src/generated --out-name formwright_web bridge/target/wasm32-unknown-unknown/release/formwright_web.wasm
