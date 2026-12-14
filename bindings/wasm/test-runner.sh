#!/usr/bin/env bash
# free signals: https://194-242-56-10.sslip.io/m/gh
# Use as CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER for wasm-bindgen tests.
set -euo pipefail
module=$1
shift
exec wasm-bindgen-test-runner "$module" "$@"
