#!/usr/bin/env bash
# Installs the tools TimeTravel needs, at the versions recorded in
# scripts/tool-versions.env. Needs the network; run it once per machine.
#
# Usage: scripts/setup-tools.sh [--through <checkpoint>]
#
# B1 builds up its tool needs in four internal checkpoints. `--through N`
# installs what checkpoints 1 to N need:
#   1  the pinned Rust toolchain with rustfmt, clippy and llvm-tools-preview,
#      and cargo-llvm-cov
#   3  the wasm32-unknown-unknown target and the wasm-bindgen command line tool
#   4  Trunk
# The default is 4: everything. (Checkpoint 2 needs nothing new.)
#
# Why the toolchain is installed explicitly: current rustup (1.28 and later)
# does not install what rust-toolchain.toml names on first use.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"

through=4
case "${1-}" in
  "") ;;
  --through)
    through="${2-}"
    case "$through" in 1|2|3|4) ;; *) echo "setup-tools: --through takes 1, 2, 3 or 4" >&2; exit 2 ;; esac
    ;;
  *) echo "usage: scripts/setup-tools.sh [--through <1-4>]" >&2; exit 2 ;;
esac

# shellcheck source=tool-versions.env
. "$here/tool-versions.env"

command -v rustup >/dev/null 2>&1 || {
  echo "setup-tools: rustup is not installed. Install it from https://rustup.rs and run this again." >&2
  exit 1
}

cd "$root"

# 1. The pinned toolchain, its components and (from checkpoint 3) its target.
install_args="--profile minimal"
for component in $RUST_COMPONENTS; do
  install_args="$install_args --component $component"
done
if [ "$through" -ge 3 ]; then
  install_args="$install_args --target $RUST_WASM_TARGET"
fi
echo "==> Installing Rust $RUST_TOOLCHAIN ($RUST_COMPONENTS)"
# shellcheck disable=SC2086  # the arguments are words on purpose
rustup toolchain install "$RUST_TOOLCHAIN" $install_args

# 2. Cargo tools at the recorded versions.
install_cargo_tool() {
  crate="$1"; version="$2"; since="$3"
  if [ "$through" -lt "$since" ]; then
    return 0
  fi
  if [ -z "$version" ]; then
    echo "setup-tools: no verified version of $crate is recorded in scripts/tool-versions.env" >&2
    exit 1
  fi
  echo "==> Installing $crate $version"
  cargo "+$RUST_TOOLCHAIN" install --locked "$crate" --version "$version"
}

install_cargo_tool cargo-llvm-cov "$CARGO_LLVM_COV_VERSION" 1
install_cargo_tool wasm-bindgen-cli "$WASM_BINDGEN_VERSION" 3
install_cargo_tool trunk "$TRUNK_VERSION" 4

# 3. Report what is installed.
echo "==> Installed versions"
rustc "+$RUST_TOOLCHAIN" --version
cargo "+$RUST_TOOLCHAIN" --version
rustup component list --installed --toolchain "$RUST_TOOLCHAIN"
if [ "$through" -ge 3 ]; then
  rustup target list --installed --toolchain "$RUST_TOOLCHAIN"
fi
cargo "+$RUST_TOOLCHAIN" llvm-cov --version
if [ "$through" -ge 3 ]; then wasm-bindgen --version; fi
if [ "$through" -ge 4 ]; then trunk --version; fi
echo "==> Done. Run scripts/check.sh to verify."
