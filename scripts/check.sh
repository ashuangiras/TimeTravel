#!/usr/bin/env bash
# The local pre-merge check for TimeTravel (NFR8.2, NFR8.3, NFR8.6).
#
# Runs, in order: 0 environment, 1 format, 2 lint, 3 build, 4 tests,
# 5 coverage. It stops at the first failure, prints the name of the failed
# step and exits non-zero.
#
# The script makes no network call of its own: tools are installed by the
# separate scripts/setup-tools.sh. (Cargo itself fetches a crate that is not
# yet in its local cache; once the dependencies are fetched the check runs
# offline. Trunk runs with --offline, so it skips its update check and refuses
# to download any tool.)
#
# From B1 checkpoint 4, step 3 also builds the viewer with Trunk (the bridge as
# its own WebAssembly module, then the viewer's) and checks that the shipped
# output does not contain the draw-count attribute, which belongs to the
# test-and-measurement build only (nor the test-only guard_check module). Step 3
# also checks that the shipped command line build holds only the `timetravel`
# program (the stderr helper is a test target) and that the viewer crate has no
# default feature.
#
# Usage: scripts/check.sh
set -u

# ---------------------------------------------------------------------------
# Switches, changed deliberately as B1 delivers each part.
# ---------------------------------------------------------------------------

# The internal checkpoint of B1 the repository has reached. Step 0 requires
# only the tools that checkpoint needs (1: the pinned toolchain and
# cargo-llvm-cov; 3: also the wasm32 target, wasm-bindgen and Node; 4: also
# Trunk), mirroring when the dependency map first needs each tool.
CHECKPOINT=4

# Steps 4 (tests) and 5 (coverage) are written but switched on only once the
# first engine tests exist. B1 checkpoint 2 set both to 1. From checkpoint 3,
# step 4 also runs the cross-surface agreement check (crates/timetravel-cli/
# tests/agreement.rs), which builds the bridge for WebAssembly and runs the
# compiled module in Node; it fails, and never skips, if Node or the WebAssembly
# tools are missing. Step 4 also runs scripts/wasm-guard-check.sh: the viewer's
# real bridge guard against a real WebAssembly trap and a real failed start, in
# Node.
ENABLE_TESTS=1
ENABLE_COVERAGE=1

# Coverage floor, in percent. Never lowered to make a step pass (NFR8.1).
COVERAGE_FLOOR=80

# ---------------------------------------------------------------------------

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
cd "$root" || exit 1

if [ ! -f "$here/tool-versions.env" ]; then
  echo "check: scripts/tool-versions.env is missing." >&2
  exit 1
fi
# shellcheck source=tool-versions.env
. "$here/tool-versions.env"

SETUP="scripts/setup-tools.sh"

# The packages the unit's commands name (unit-test-instructions.md).
COVERAGE_PACKAGES="-p timetravel-contract -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core"
# Report only the engine and contract packages (NFR Design Q4).
COVERAGE_IGNORE='crates/timetravel-(cli|bridge|viewer-core|viewer|measure)/'

fail() {
  # $1 step number, $2 step name
  echo "" >&2
  echo "check: FAILED at step $1 ($2)" >&2
  exit 1
}

# run_step <number> <name> <command...>
run_step() {
  number="$1"; name="$2"; shift 2
  echo ""
  echo "==> Step $number: $name"
  "$@" || fail "$number" "$name"
}

skip_step() {
  echo ""
  echo "==> Step $1: $2 - skipped ($3)"
}

# ---------------------------------------------------------------------------
# Step 0: environment
# ---------------------------------------------------------------------------

problems=0
problem() {
  echo "  missing or wrong: $1" >&2
  problems=$((problems + 1))
}

check_environment() {
  if ! command -v rustup >/dev/null 2>&1; then
    problem "rustup is not installed (https://rustup.rs)"
    return
  fi

  # The toolchain file and the versions file must agree.
  file_channel="$(sed -n 's/^channel *= *"\(.*\)".*/\1/p' rust-toolchain.toml 2>/dev/null)"
  if [ "$file_channel" != "$RUST_TOOLCHAIN" ]; then
    problem "rust-toolchain.toml names '$file_channel' but scripts/tool-versions.env records '$RUST_TOOLCHAIN'"
  fi

  if ! rustup toolchain list | grep -q "^$RUST_TOOLCHAIN-"; then
    problem "Rust toolchain $RUST_TOOLCHAIN is not installed"
    return
  fi
  active="$(rustc --version 2>/dev/null)"
  case "$active" in
    "rustc $RUST_TOOLCHAIN "*) ;;
    *) problem "active rustc is '$active', expected $RUST_TOOLCHAIN" ;;
  esac

  components="$(rustup component list --installed --toolchain "$RUST_TOOLCHAIN" 2>/dev/null)"
  for component in $RUST_COMPONENTS; do
    # llvm-tools-preview is listed by rustup as llvm-tools-<target>.
    prefix="${component%-preview}"
    if ! printf '%s\n' "$components" | grep -q "^$prefix-"; then
      problem "Rust component $component is not installed for $RUST_TOOLCHAIN"
    fi
  done

  cov="$(cargo llvm-cov --version 2>/dev/null)"
  if [ "$cov" != "cargo-llvm-cov $CARGO_LLVM_COV_VERSION" ]; then
    problem "cargo-llvm-cov is '${cov:-not installed}', expected $CARGO_LLVM_COV_VERSION"
  fi

  if [ "$CHECKPOINT" -ge 3 ]; then
    if ! rustup target list --installed --toolchain "$RUST_TOOLCHAIN" 2>/dev/null | grep -qx "$RUST_WASM_TARGET"; then
      problem "target $RUST_WASM_TARGET is not installed for $RUST_TOOLCHAIN"
    fi
    wb="$(wasm-bindgen --version 2>/dev/null)"
    if [ -z "$WASM_BINDGEN_VERSION" ] || [ "$wb" != "wasm-bindgen $WASM_BINDGEN_VERSION" ]; then
      problem "wasm-bindgen is '${wb:-not installed}', expected '$WASM_BINDGEN_VERSION'"
    fi
    # The command line tool must match the library in Cargo.lock exactly.
    lock_wb="$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/version = |"/, ""); print; exit }' Cargo.lock 2>/dev/null)"
    if [ -n "$lock_wb" ] && [ "$lock_wb" != "$WASM_BINDGEN_VERSION" ]; then
      problem "Cargo.lock resolves the wasm-bindgen library to $lock_wb but scripts/tool-versions.env records $WASM_BINDGEN_VERSION"
    fi
    node_version="$(node --version 2>/dev/null)"
    node_major="${node_version#v}"
    node_major="${node_major%%.*}"
    case "$node_major" in
      ''|*[!0-9]*) problem "Node is not installed (needed as the local WebAssembly test runner)" ;;
      *) [ "$node_major" -ge "$NODE_MIN_MAJOR" ] || problem "Node is $node_version, expected major $NODE_MIN_MAJOR or later" ;;
    esac
  fi

  if [ "$CHECKPOINT" -ge 4 ]; then
    tr="$(trunk --version 2>/dev/null)"
    if [ -z "$TRUNK_VERSION" ] || [ "$tr" != "trunk $TRUNK_VERSION" ]; then
      problem "Trunk is '${tr:-not installed}', expected '$TRUNK_VERSION'"
    fi
  fi
}

echo ""
echo "==> Step 0: environment (B1 checkpoint $CHECKPOINT)"
check_environment
if [ "$problems" -ne 0 ]; then
  echo "  Fix: run $SETUP --through $CHECKPOINT (needs the network), then run this again." >&2
  fail 0 "environment"
fi
echo "  rust $RUST_TOOLCHAIN, components: $RUST_COMPONENTS, cargo-llvm-cov $CARGO_LLVM_COV_VERSION"
if [ "$CHECKPOINT" -ge 3 ]; then
  echo "  target $RUST_WASM_TARGET, wasm-bindgen $WASM_BINDGEN_VERSION, node $(node --version)"
fi
if [ "$CHECKPOINT" -ge 4 ]; then
  echo "  trunk $TRUNK_VERSION"
fi

# ---------------------------------------------------------------------------
# Steps 1 to 3: format, lint, build
# ---------------------------------------------------------------------------

# The bridge and the viewer are also linted and built for WebAssembly, where
# their generated glue is compiled (it is compiled only for that target). The
# viewer is linted both ways: as shipped and with the test-and-measurement
# feature, which is off by default.
lint() {
  cargo clippy --workspace --all-targets --locked -- -D warnings || return 1
  if [ "$CHECKPOINT" -ge 3 ]; then
    cargo clippy -p timetravel-bridge --target "$RUST_WASM_TARGET" --locked -- -D warnings || return 1
  fi
  if [ "$CHECKPOINT" -ge 4 ]; then
    cargo clippy -p timetravel-viewer --target "$RUST_WASM_TARGET" --locked -- -D warnings || return 1
    cargo clippy -p timetravel-viewer --target "$RUST_WASM_TARGET" --features measure --locked -- -D warnings || return 1
  fi
}

# The draw count is an attribute that exists only in the test-and-measurement
# build (the `measure` feature, off by default). The shipped viewer must not
# contain its name anywhere in its built files (dist/viewer).
DRAW_COUNT_ATTRIBUTE="data-draw-count"
SHIPPED_DIST="dist/viewer"
MEASURE_DIST="dist/viewer-measure"

# Builds the viewer with Trunk: the engine's bridge module is built separately
# by the pre-build hook in Trunk.toml, then the viewer's own module. --offline
# makes Trunk skip its update check and refuse to download any tool.
build_viewer() {
  trunk build --release --offline --locked || return 1
  for built in index.html bridge-loader.js bridge-loader-core.js bridge/timetravel_bridge.js bridge/timetravel_bridge_bg.wasm; do
    if [ ! -f "$SHIPPED_DIST/$built" ]; then
      echo "check: the shipped viewer is missing $SHIPPED_DIST/$built" >&2
      return 1
    fi
  done
  # The measurement variant is built as the control for the check below: it
  # must contain the attribute, or the check proves nothing.
  trunk build --release --offline --locked --features measure --dist "$MEASURE_DIST" || return 1
  if ! grep -rqa "$DRAW_COUNT_ATTRIBUTE" "$MEASURE_DIST"; then
    echo "check: the measurement build does not contain $DRAW_COUNT_ATTRIBUTE, so the shipped-output check cannot be trusted." >&2
    return 1
  fi
  # Build the shipped variant last, so dist/viewer is what the check judges and
  # what `trunk serve` shows.
  trunk build --release --offline --locked || return 1
  if grep -rqa "$DRAW_COUNT_ATTRIBUTE" "$SHIPPED_DIST"; then
    echo "check: the shipped viewer contains $DRAW_COUNT_ATTRIBUTE (it belongs to the measurement build only):" >&2
    grep -rla "$DRAW_COUNT_ATTRIBUTE" "$SHIPPED_DIST" >&2
    return 1
  fi
  echo "  shipped viewer ($SHIPPED_DIST) does not contain $DRAW_COUNT_ATTRIBUTE; the measurement build does"
  # The test-only guard-check module (an example target of the viewer crate)
  # must not be shipped, in any file or file name.
  if grep -rqa "guard_check" "$SHIPPED_DIST" || find "$SHIPPED_DIST" -name '*guard_check*' | grep -q .; then
    echo "check: the shipped viewer contains the test-only guard_check module:" >&2
    grep -rla "guard_check" "$SHIPPED_DIST" >&2
    return 1
  fi
  echo "  shipped viewer ($SHIPPED_DIST) does not contain the test-only guard_check module"
}

build() {
  cargo build --workspace --locked || return 1
  check_cli_artifacts || return 1
  if [ "$CHECKPOINT" -ge 3 ]; then
    cargo build -p timetravel-bridge --target "$RUST_WASM_TARGET" --locked || return 1
  fi
  if [ "$CHECKPOINT" -ge 4 ]; then
    check_viewer_features || return 1
    build_viewer || return 1
  fi
}

# The shipped command line tool is the one `timetravel` program. The helper that
# checks the real standard error of a panicking run (tests/panic_text.rs) is a
# test target, built only by `cargo test`, never by a build.
check_cli_artifacts() {
  executables="$(cargo build --release -p timetravel-cli --locked --message-format=json | grep -o '"executable":"[^"]*"' || true)"
  total="$(printf '%s\n' "$executables" | grep -c . || true)"
  only="$(printf '%s\n' "$executables" | grep -c '/timetravel"$' || true)"
  if [ "$total" -ne 1 ] || [ "$only" -ne 1 ]; then
    echo "check: 'cargo build --release -p timetravel-cli' must build exactly one program, timetravel; it built:" >&2
    printf '%s\n' "$executables" >&2
    return 1
  fi
  echo "  cargo build --release -p timetravel-cli builds only the timetravel program (the stderr helper is a test target)"
}

# The draw count belongs to the `measure` feature, which must stay off by
# default: the viewer crate declares no default feature. (The output check in
# build_viewer then proves the built files.)
check_viewer_features() {
  if grep -Eq '^[[:space:]]*default[[:space:]]*=' crates/timetravel-viewer/Cargo.toml; then
    echo "check: crates/timetravel-viewer/Cargo.toml declares a default feature; the measure feature must be off by default." >&2
    return 1
  fi
  echo "  the viewer crate declares no default feature (measure is off unless asked for)"
}

run_step 1 "format" cargo fmt --all --check
run_step 2 "lint" lint
run_step 3 "build" build

# ---------------------------------------------------------------------------
# Step 4: tests
# ---------------------------------------------------------------------------

# All native tests (which include the cross-surface agreement check, with the
# compiled bridge in Node) and, from checkpoint 3, the real-trap check: the
# viewer's real bridge guard against a real WebAssembly trap and a real failed
# start, in Node (scripts/wasm-guard-check.sh).
run_tests() {
  cargo test --workspace --locked || return 1
  if [ "$CHECKPOINT" -ge 3 ]; then
    bash scripts/wasm-guard-check.sh || return 1
  fi
}

if [ "$ENABLE_TESTS" -eq 1 ]; then
  run_step 4 "tests" run_tests
else
  skip_step 4 "tests" "switched on at B1 checkpoint 2, when the first engine tests exist"
fi

# ---------------------------------------------------------------------------
# Step 5: coverage (engine, EngineApi, shared contract and decoder only)
# ---------------------------------------------------------------------------

if [ "$ENABLE_COVERAGE" -eq 1 ]; then
  # shellcheck disable=SC2086  # the package list is words on purpose
  run_step 5 "coverage" cargo llvm-cov test $COVERAGE_PACKAGES \
    --locked --ignore-filename-regex "$COVERAGE_IGNORE" --fail-under-lines "$COVERAGE_FLOOR"
  echo "  line coverage floor $COVERAGE_FLOOR% met; scope: engine, EngineApi, shared contract, decoder"
else
  skip_step 5 "coverage" "switched on at B1 checkpoint 2, when the first engine tests exist"
fi

echo ""
echo "check: PASSED"
