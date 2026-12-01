#!/usr/bin/env bash
# Builds the forced-wide bridge MEASUREMENT module (NFR3.5): the bridge with the
# engine's test-only `force-wide` feature on, so every exact operation tries the
# wide arithmetic path first. It is a second WebAssembly output, kept apart from
# the shipped bridge:
#
#   - its own target directory, target/bridge-measure/ (so it never overwrites the
#     shipped build in target/ or the viewer's module in target/viewer-bridge/);
#   - its wasm-bindgen output in target/bridge-measure/pkg/, which the measurement
#     page loads through ?bridge=wide (measure/serve.mjs mounts it as /bridge-wide/);
#   - never copied into dist/viewer.
#
# No manifest feature is added to the bridge: Cargo accepts a dependency's feature
# in the form --features timetravel-engine/force-wide. (A plain `--features
# force-wide` would fail, because the bridge declares no such feature.)
#
# Needs the wasm32 target and the wasm-bindgen command line tool at the version in
# scripts/tool-versions.env (scripts/setup-tools.sh). Not part of scripts/check.sh;
# the check builds its own control copy (target/marker-bridge) to prove the marker.
#
# Usage: bash scripts/measure-bridge-wide.sh
set -eu

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
# shellcheck source=tool-versions.env
. "$here/tool-versions.env"
cd "$root"

found="$(wasm-bindgen --version 2>/dev/null || true)"
if [ "$found" != "wasm-bindgen $WASM_BINDGEN_VERSION" ]; then
  echo "measure-bridge-wide: wasm-bindgen is '${found:-not installed}', expected $WASM_BINDGEN_VERSION. Run scripts/setup-tools.sh." >&2
  exit 1
fi

cargo build -p timetravel-bridge --target "$RUST_WASM_TARGET" --release --locked \
  --target-dir target/bridge-measure --features timetravel-engine/force-wide
rm -rf target/bridge-measure/pkg
wasm-bindgen --target web --no-typescript --out-name timetravel_bridge \
  --out-dir target/bridge-measure/pkg \
  "target/bridge-measure/$RUST_WASM_TARGET/release/timetravel_bridge.wasm"

# The marker is compiled in by the feature alone: finding it proves this really
# is the forced-wide build and not the shipped one.
if ! grep -qa "TT_FORCE_WIDE_MARKER" target/bridge-measure/pkg/timetravel_bridge_bg.wasm; then
  echo "measure-bridge-wide: the output does not contain TT_FORCE_WIDE_MARKER, so it is not a forced-wide build." >&2
  exit 1
fi
echo "measure-bridge-wide: wrote target/bridge-measure/pkg/ ($(wc -c < target/bridge-measure/pkg/timetravel_bridge_bg.wasm | tr -d ' ') bytes of WebAssembly; contains TT_FORCE_WIDE_MARKER)"
