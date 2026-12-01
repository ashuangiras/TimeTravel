#!/usr/bin/env bash
# Builds the browser bridge as its OWN WebAssembly module, separate from the
# viewer's module (NFR10.12), and writes it, with its generated loader glue, to
# target/viewer-bridge/, from where Trunk copies it into the viewer's output
# (see crates/timetravel-viewer/index.html).
#
# Trunk runs this as a pre-build hook (see Trunk.toml), so one `trunk build`
# builds both modules. It can also be run by hand.
#
# Needs the pinned toolchain's wasm32 target and the wasm-bindgen command line
# tool at the version in scripts/tool-versions.env (scripts/setup-tools.sh).
#
# Usage: bash scripts/build-bridge-module.sh   (Trunk runs it the same way)
set -eu

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
# shellcheck source=tool-versions.env
. "$here/tool-versions.env"
cd "$root"

found="$(wasm-bindgen --version 2>/dev/null || true)"
if [ "$found" != "wasm-bindgen $WASM_BINDGEN_VERSION" ]; then
  echo "build-bridge-module: wasm-bindgen is '${found:-not installed}', expected $WASM_BINDGEN_VERSION. Run scripts/setup-tools.sh." >&2
  exit 1
fi

cargo build -p timetravel-bridge --target "$RUST_WASM_TARGET" --release --locked
rm -rf target/viewer-bridge
wasm-bindgen --target web --no-typescript --out-name timetravel_bridge \
  --out-dir target/viewer-bridge \
  "target/$RUST_WASM_TARGET/release/timetravel_bridge.wasm"
echo "build-bridge-module: wrote target/viewer-bridge/ ($(wc -c < target/viewer-bridge/timetravel_bridge_bg.wasm | tr -d ' ') bytes of WebAssembly)"
