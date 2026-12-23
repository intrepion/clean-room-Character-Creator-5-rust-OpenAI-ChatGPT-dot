#!/usr/bin/env bash
# The mobile bridge uses size-optimized release with thin LTO, one codegen
# unit and stripped debuginfo. Run the actual desktop packer with the same
# profile. The comparator still requires exact vertex AND index bytes.
set -euo pipefail
cd "$(dirname "$0")/../../.."
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s
export CARGO_PROFILE_RELEASE_LTO=thin
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_STRIP=debuginfo
cargo run --manifest-path graphics/render/Cargo.toml --locked --release --example compare_preview -- "$@"
