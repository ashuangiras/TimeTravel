#!/usr/bin/env bash
# Runs the viewer's REAL bridge guard against a REAL WebAssembly trap and a real
# failed start, in Node (the already-approved local WebAssembly test runner).
#
# What it builds:
#   - the engine's bridge module (timetravel-bridge), for the good answers;
#   - the test-only module crates/timetravel-viewer/src/guard_check.rs, an
#     example target of the viewer crate: the viewer's own bridge guard and
#     viewer logic compiled for WebAssembly. Trunk never builds it and dist/
#     never holds it.
# Then scripts/wasm-guard-check.mjs loads both and runs the cases, together with
# the three import-free JavaScript cores of the page (the loader core, the
# bridge client core and the worker core), each loaded from its text.
#
# Offline once the tools and crates are installed (NFR9.2). Run by
# scripts/check.sh step 4, and usable by hand.
#
# Usage: scripts/wasm-guard-check.sh
set -eu

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
# shellcheck source=tool-versions.env
. "$here/tool-versions.env"
cd "$root"

found="$(wasm-bindgen --version 2>/dev/null || true)"
if [ "$found" != "wasm-bindgen $WASM_BINDGEN_VERSION" ]; then
  echo "wasm-guard-check: wasm-bindgen is '${found:-not installed}', expected $WASM_BINDGEN_VERSION. Run scripts/setup-tools.sh." >&2
  exit 1
fi
if ! command -v node >/dev/null 2>&1; then
  echo "wasm-guard-check: Node is not installed (the required local WebAssembly test runner)." >&2
  exit 1
fi

out="target/guard-check"
rm -rf "$out"

cargo build -p timetravel-bridge --target "$RUST_WASM_TARGET" --locked
cargo build -p timetravel-viewer --example guard_check --target "$RUST_WASM_TARGET" --locked

wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge \
  --out-dir "$out/bridge" "target/$RUST_WASM_TARGET/debug/timetravel_bridge.wasm"
wasm-bindgen --target nodejs --no-typescript --out-name guard_check \
  --out-dir "$out/guard" "target/$RUST_WASM_TARGET/debug/examples/guard_check.wasm"

node scripts/wasm-guard-check.mjs "$out/guard" "$out/bridge" \
  crates/timetravel-viewer/bridge-loader-core.js \
  crates/timetravel-viewer/bridge-client-core.js \
  crates/timetravel-viewer/bridge-worker-core.js
