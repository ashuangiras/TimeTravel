#!/usr/bin/env bash
# The local pre-merge check for TimeTravel (NFR8.2, NFR8.3, NFR8.6).
#
# Runs, in order: 0 environment, 1 format, 2 lint, 2b lint with the force-wide
# feature (engine and exact crate), 3 build (with the shipped-build marker
# checks), 3b dependency confinement, 3c test-data size and presence, 3d the
# downstream example as a standalone package, 4 tests,
# 4b the engine and exact-crate suites with force-wide, 4c the cross-surface
# matrix, 5 coverage. It stops at the
# first failure, prints the name of the failed step and exits non-zero. Each
# step's wall-clock time is printed when it ends, and a table of the times and the
# total at the end (or at the failure), so a slow step can be named (the aim is
# about five minutes; a slow step is reported, never dropped).
#
# From U2: the `force-wide` feature (a test-and-measurement harness that
# tries the wide arithmetic path first; the engine's feature forwards to the
# exact crate's) is linted and tested as separate steps,
# and the shipped command line tool and bridge are searched for the marker
# string it compiles in (TT_FORCE_WIDE_MARKER); control builds with the feature,
# each in its own target directory (target/marker-cli, target/marker-bridge), must
# contain it so the search is proven. Step 3b keeps the big-integer crate inside
# the exact crate's wide-arithmetic file; step 3c keeps committed test data small.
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
# test-and-measurement build only (nor the test-only guard_check module). From
# U5, that search covers every measurement-only name (the hook, the bridge-memory
# accessor, the two measurement JavaScript files, `engineMs` and the `tt:`
# marks; from U6 also the injection hook and the keyboard marks), the
# measurement variant is built from index-measure.html, and each name
# is proved present in dist/viewer-measure. Step 3
# also checks that the shipped command line build holds only the `timetravel`
# program (the stderr helper is a test target) and that the viewer crate has no
# default feature.
#
# From U4, step 4c runs the cross-surface matrix on demand-only tests (marked
# #[ignore], so steps 4 and 5 never run them): the 821-request matrix on the
# library, the real program and the compiled bridge, the command line half of the
# 24,000/24,001 check, and the engine crate's half (the library against the
# independent reference model). Two named cargo commands, never `--ignored` for the
# whole workspace (that would also run the fixture-writing tests). Each command's
# output is captured and printed, and must hold exactly one `test result:` line
# reading `ok. <declared count> passed; 0 failed`; a declared count of zero, a
# renamed test or a filter that matches nothing fails the step. Step 4c has its
# own timer. The same two commands are in the README for on-demand runs.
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
COVERAGE_PACKAGES="-p timetravel-contract -p timetravel-exact -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core"
# Report only the engine, exact-arithmetic and contract packages (NFR Design Q4).
COVERAGE_IGNORE='crates/timetravel-(cli|bridge|viewer-core|viewer|measure)/'

# ---------------------------------------------------------------------------
# Step timing. SECONDS is the shell's own count of seconds since it started,
# so it is also the running total of the run.
# ---------------------------------------------------------------------------

TIME_AIM_SECONDS=300
STEP_TIMES=""

format_time() {
  printf '%dm %02ds' $(($1 / 60)) $(($1 % 60))
}

# record_time <number> <name> <seconds or text>
record_time() {
  line="$(printf '  %-4s %-40s %s' "$1" "$2" "$3")"
  STEP_TIMES="${STEP_TIMES}${line}
"
}

print_times() {
  [ -n "$STEP_TIMES" ] || return 0
  echo "" >&2
  echo "==> Step times" >&2
  printf '%s' "$STEP_TIMES" >&2
  printf '  %-4s %-40s %s (aim: about %s)\n' "" "total" "$(format_time "$SECONDS")" "$(format_time "$TIME_AIM_SECONDS")" >&2
}

fail() {
  # $1 step number, $2 step name
  echo "" >&2
  echo "check: FAILED at step $1 ($2)" >&2
  print_times
  exit 1
}

# run_step <number> <name> <command...>
run_step() {
  number="$1"; name="$2"; shift 2
  echo ""
  echo "==> Step $number: $name"
  started=$SECONDS
  if ! "$@"; then
    record_time "$number" "$name" "FAILED after $(format_time $((SECONDS - started)))"
    fail "$number" "$name"
  fi
  elapsed=$((SECONDS - started))
  record_time "$number" "$name" "$(format_time "$elapsed")"
  echo "  step $number took $(format_time "$elapsed") (total so far $(format_time "$SECONDS"))"
}

skip_step() {
  echo ""
  echo "==> Step $1: $2 - skipped ($3)"
  record_time "$1" "$2" "skipped"
}

# timed_part <label> <command...>: prints the time of a part of a long step.
timed_part() {
  part_label="$1"; shift
  part_started=$SECONDS
  "$@" || return 1
  echo "  [$part_label took $(format_time $((SECONDS - part_started)))]"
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
env_started=$SECONDS
check_environment
if [ "$problems" -ne 0 ]; then
  echo "  Fix: run $SETUP --through $CHECKPOINT (needs the network), then run this again." >&2
  record_time 0 "environment" "FAILED after $(format_time $((SECONDS - env_started)))"
  fail 0 "environment"
fi
record_time 0 "environment" "$(format_time $((SECONDS - env_started)))"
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

# The measurement-only names (SC8, NFR4.4): the draw-count attribute, the
# hook, the bridge-memory accessor, the two measurement JavaScript files, the
# worker's `engineMs` field, each of the performance and keyboard marks and,
# from U6, the injection hook `__ttInject` with its members `delayWindows`,
# `failNextWindow` and `holdApplied`, written out
# by full name (not the generic words `setView` or `memory`). They exist only in
# the test-and-measurement build (the `measure` feature, off by default, and the
# files index-measure.html loads). The shipped viewer must not contain any of
# them anywhere in its built files (dist/viewer), and the measurement build must
# contain every one, or the search proves nothing.
MEASURE_NAMES="__ttMeasure __ttBridgeMemoryBytes bridge-loader-measure bridge-worker-measure data-draw-count engineMs tt:request-wanted tt:request-sent tt:response-received tt:parsed tt:applied tt:first-draw tt:draw-start tt:draw-end tt:worker-created tt:worker-ready __ttInject delayWindows failNextWindow holdApplied tt:key-down tt:move-started tt:move-completed tt:focus-frame tt:inject-held tt:inject-released"
SHIPPED_DIST="dist/viewer"
MEASURE_DIST="dist/viewer-measure"
# The page the measurement variant is built from: a copy of index.html that
# loads the measurement variants of the shim and the worker. Trunk writes it
# out as the site root with --html-output index.html.
MEASURE_PAGE="crates/timetravel-viewer/index-measure.html"

# Every file a built viewer folder must hold: the shipped page and its worker,
# or the measurement page with its measurement shim and worker.
require_built_files() {
  # $1 folder, $2 label, the rest the file names (local: this script's other
  # functions, run_step among them, keep their own variables of the same names)
  local folder="$1" label="$2" built
  shift 2
  for built in "$@"; do
    if [ ! -f "$folder/$built" ]; then
      echo "check: the $label is missing $folder/$built" >&2
      return 1
    fi
  done
}

# Searches a built folder for every measurement-only name: with `absent` none
# may be found (the shipped viewer, listing the files that hold it); with
# `present` each must be found (the measurement build, the control that proves
# the search).
check_measure_names() {
  # $1 folder, $2 absent or present
  local folder="$1" want="$2" bad=0 marker_name
  for marker_name in $MEASURE_NAMES; do
    if grep -rqaF -- "$marker_name" "$folder"; then
      if [ "$want" = "absent" ]; then
        echo "check: the shipped viewer contains $marker_name (it belongs to the measurement build only):" >&2
        grep -rlaF -- "$marker_name" "$folder" >&2
        bad=1
      fi
    elif [ "$want" = "present" ]; then
      echo "check: the measurement build does not contain $marker_name, so the shipped-output check cannot be trusted." >&2
      bad=1
    fi
  done
  return "$bad"
}

# Builds the viewer with Trunk: the engine's bridge module is built separately
# by the pre-build hook in Trunk.toml, then the viewer's own module. --offline
# makes Trunk skip its update check and refuse to download any tool. The
# measurement variant is built from its own page (index-measure.html) with
# `--html-output index.html`, so dist/viewer-measure has the measurement page as
# its index.html; the same command is in the Trunk.toml header and in
# measure/README.md.
build_viewer() {
  trunk build --release --offline --locked || return 1
  require_built_files "$SHIPPED_DIST" "shipped viewer" index.html bridge-loader.js bridge-loader-core.js bridge-client-core.js bridge-worker.js bridge-worker-core.js bridge/timetravel_bridge.js bridge/timetravel_bridge_bg.wasm || return 1
  # The measurement variant is built as the control for the check below: it
  # must contain every name, or the check proves nothing.
  trunk build --release --offline --locked --features measure --dist "$MEASURE_DIST" --html-output index.html "$MEASURE_PAGE" || return 1
  require_built_files "$MEASURE_DIST" "measurement build" index.html bridge-loader-measure.js bridge-loader-core.js bridge-client-core.js bridge-worker-measure.js bridge-worker-core.js bridge/timetravel_bridge.js bridge/timetravel_bridge_bg.wasm || return 1
  if ! grep -qF "bridge-loader-measure.js" "$MEASURE_DIST/index.html"; then
    echo "check: $MEASURE_DIST/index.html is not the measurement page (it does not load bridge-loader-measure.js)." >&2
    return 1
  fi
  check_measure_names "$MEASURE_DIST" present || return 1
  # Build the shipped variant last, so dist/viewer is what the check judges and
  # what `trunk serve` shows.
  trunk build --release --offline --locked || return 1
  check_measure_names "$SHIPPED_DIST" absent || return 1
  # The recorded-response mode (Bolt 8, U7) never reaches the shipped viewer: none
  # of its fixed strings and none of the fixture names (the script fails when its
  # own lists are empty or too short). The test seam of the script is unset here.
  env -u TT_MARKERS_LIST_FILE -u TT_MARKERS_GRID_DIR -u TT_MARKERS_VIEWER_DIR bash scripts/check-shipped-markers.sh "$SHIPPED_DIST" || return 1
  echo "  shipped viewer ($SHIPPED_DIST) contains none of the measurement names ($MEASURE_NAMES); the measurement build contains every one"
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
  # The shipped outputs exist now (the command line tool above, the bridge module
  # by the viewer build), so they can be searched.
  check_force_wide_features || return 1
  check_marker || return 1
}

# ---------------------------------------------------------------------------
# The force-wide harness must leave no trace in a shipped build (NFR3.5,
# NFR10.9). The `force-wide` marker string is compiled only under the feature
# of the exact crate (`crates/timetravel-exact/src/wide.rs`), which the engine's
# `force-wide` feature forwards. Three proofs: the dependency listing of the
# shipped command line tool and bridge shows the engine and the exact crate
# without the feature; the shipped outputs do not contain the marker; and a
# control build of each with the feature on, in its own target directory so it
# never touches the main build cache, does contain it (so the search is shown to
# work).
# ---------------------------------------------------------------------------

FORCE_WIDE_MARKER="TT_FORCE_WIDE_MARKER"
MARKER_CLI_TARGET="target/marker-cli"
MARKER_BRIDGE_TARGET="target/marker-bridge"

# The line of one crate in a package's normal dependency list, with its enabled
# features: crate_line <crate> <package> [more cargo tree arguments]
crate_line() {
  crate="$1"; pkg="$2"; shift 2
  cargo tree -p "$pkg" -e normal --locked --format '{p} [{f}]' --prefix none "$@" | grep "^$crate " | sort -u
}

# expect_features <label> <package> [more cargo tree arguments for the shipped form]
# Checked for the engine and for the exact crate, which the engine's feature forwards to.
check_engine_features_of() {
  label="$1"; pkg="$2"; shift 2
  for crate in timetravel-engine timetravel-exact; do
    shipped="$(crate_line "$crate" "$pkg" "$@")"
    if [ -z "$shipped" ]; then
      echo "check: cargo tree shows no $crate under $pkg ($label); the feature check cannot be trusted." >&2
      return 1
    fi
    case "$shipped" in
      *force-wide*)
        echo "check: the shipped $label enables the force-wide feature of $crate:" >&2
        echo "  $shipped" >&2
        return 1 ;;
    esac
    control="$(crate_line "$crate" "$pkg" "$@" --features timetravel-engine/force-wide)"
    case "$control" in
      *force-wide*) ;;
      *)
        echo "check: the control listing of $label with --features timetravel-engine/force-wide does not show force-wide on $crate, so the feature check proves nothing:" >&2
        echo "  $control" >&2
        return 1 ;;
    esac
    echo "  shipped $label: $crate features [] (cargo tree); the control listing shows force-wide"
  done
}

check_force_wide_features() {
  check_engine_features_of "command line tool" timetravel-cli || return 1
  check_engine_features_of "bridge (wasm32)" timetravel-bridge --target "$RUST_WASM_TARGET" || return 1
}

expect_no_marker() {
  # $1 file, $2 what it is
  if [ ! -s "$1" ]; then
    echo "check: $1 ($2) is missing, so it cannot be searched for $FORCE_WIDE_MARKER." >&2
    return 1
  fi
  if grep -qa "$FORCE_WIDE_MARKER" "$1"; then
    echo "check: the shipped $2 ($1) contains $FORCE_WIDE_MARKER; force-wide belongs to the test and measurement builds only." >&2
    return 1
  fi
  echo "  shipped $2 ($1) does not contain $FORCE_WIDE_MARKER"
}

expect_marker() {
  # $1 file, $2 what it is
  if [ ! -s "$1" ]; then
    echo "check: the control build output $1 ($2) is missing." >&2
    return 1
  fi
  if ! grep -qa "$FORCE_WIDE_MARKER" "$1"; then
    echo "check: the control $2 ($1) built with force-wide does not contain $FORCE_WIDE_MARKER, so the shipped-output search proves nothing." >&2
    return 1
  fi
  echo "  control $2 ($1) contains $FORCE_WIDE_MARKER"
}

control_cli_build() {
  CARGO_TARGET_DIR="$MARKER_CLI_TARGET" cargo build --release -p timetravel-cli \
    --features timetravel-engine/force-wide --locked || return 1
  expect_marker "$MARKER_CLI_TARGET/release/timetravel" "command line build"
}

control_bridge_build() {
  CARGO_TARGET_DIR="$MARKER_BRIDGE_TARGET" cargo build --release -p timetravel-bridge \
    --target "$RUST_WASM_TARGET" --features timetravel-engine/force-wide --locked || return 1
  expect_marker "$MARKER_BRIDGE_TARGET/$RUST_WASM_TARGET/release/timetravel_bridge.wasm" "bridge build"
}

check_marker() {
  # The shipped command line tool (built by check_cli_artifacts), the bridge as the
  # build script makes it and the bridge as Trunk copies it into the shipped viewer.
  expect_no_marker "target/release/timetravel" "command line tool" || return 1
  expect_no_marker "target/$RUST_WASM_TARGET/release/timetravel_bridge.wasm" "bridge module" || return 1
  expect_no_marker "$SHIPPED_DIST/bridge/timetravel_bridge_bg.wasm" "viewer bridge module" || return 1
  timed_part "control command line build" control_cli_build || return 1
  timed_part "control bridge build" control_bridge_build || return 1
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
# The force-wide feature is linted on its own, next to the ordinary run
# (a separate invocation, so the feature never changes the ordinary result).
lint_force_wide() {
  cargo clippy -p timetravel-engine -p timetravel-exact --all-targets --features force-wide --locked -- -D warnings
}
run_step 2b "lint (engine and exact, force-wide)" lint_force_wide
run_step 3 "build and shipped-build marker checks" build

# ---------------------------------------------------------------------------
# Step 3b: dependency confinement (NFR10.9, NFR1.7, NFR2.6)
#
# The big-integer crate is used in the exact crate's wide-arithmetic file only. The
# exact crate depends on num-bigint 0.5.1 and the engine reaches it only through
# the exact crate; the engine, the command line tool and the bridge (for
# WebAssembly) depend on no num-rational in their normal tree; the test-only
# num-rational (and with it a second num-bigint 0.4.x) is the only thing that
# depends on the 0.4 copy; the contract depends on serde and serde_json only.
# tests/ (the reference model) is not searched.
# ---------------------------------------------------------------------------

BIGINT_ONLY_FILE="crates/timetravel-exact/src/wide.rs"
BIGINT_PINNED="num-bigint v0.5.1"

# (1) the source search: the names of the big-integer family in code appear in the
# one file, and no public item or re-export mentions them.
check_bigint_source() {
  hits="$(grep -rlE 'num_(bigint|integer|traits|rational)' --include='*.rs' crates/*/src | sort || true)"
  if [ "$hits" != "$BIGINT_ONLY_FILE" ]; then
    echo "check: the big-integer crates (num_bigint, num_integer, num_traits, num_rational) must be named only in $BIGINT_ONLY_FILE; found in:" >&2
    printf '%s\n' "${hits:-<no file at all, so the search proves nothing>}" >&2
    return 1
  fi
  exposed="$(grep -nE '(^|[^a-z_])pub(\([a-z]+\))? .*(BigInt|BigUint|num_[a-z]+)' "$BIGINT_ONLY_FILE" | grep -vE '^[0-9]+:[[:space:]]*//' || true)"
  if [ -n "$exposed" ]; then
    echo "check: $BIGINT_ONLY_FILE exposes a big-integer item or re-export:" >&2
    printf '%s\n' "$exposed" >&2
    return 1
  fi
  direct="$(grep -E '^(num-integer|num-traits)[[:space:]]*=' crates/timetravel-exact/Cargo.toml || true)"
  if [ -n "$direct" ]; then
    echo "  the exact crate's manifest lists these as direct dependencies (pinned by Cargo.lock):"
    printf '    %s\n' "$direct"
  fi
  echo "  big-integer crates are named only in $BIGINT_ONLY_FILE, and no public item or re-export mentions them"
}

# (2) <label> <cargo tree selection arguments>: num-bigint 0.5.1 is in the normal
# tree, only timetravel-exact depends on it, only the engine depends on
# timetravel-exact, and num-rational and the 0.4 copy are not there.
check_bigint_tree() {
  label="$1"; shift
  forward="$(cargo tree "$@" -e normal --locked --prefix none)" || return 1
  if ! printf '%s\n' "$forward" | grep -qx "$BIGINT_PINNED"; then
    echo "check: cargo tree ($label, normal) does not show $BIGINT_PINNED." >&2
    return 1
  fi
  if printf '%s\n' "$forward" | grep -qE '^num-rational |^num-bigint v0\.4'; then
    echo "check: cargo tree ($label, normal) shows num-rational or num-bigint 0.4 (test-only crates):" >&2
    printf '%s\n' "$forward" | grep -E '^num-rational |^num-bigint v0\.4' >&2
    return 1
  fi
  dependents="$(cargo tree "$@" -e normal --locked -i "num-bigint@0.5.1" --prefix depth --depth 1 | grep -v '^0' || true)"
  if [ -z "$dependents" ] || printf '%s\n' "$dependents" | grep -qv '^1timetravel-exact '; then
    echo "check: in the normal tree ($label), $BIGINT_PINNED must be reached only through timetravel-exact; its dependents are:" >&2
    printf '%s\n' "${dependents:-<none>}" >&2
    return 1
  fi
  exact_dependents="$(cargo tree "$@" -e normal --locked -i "timetravel-exact" --prefix depth --depth 1 | grep -v '^0' || true)"
  if [ -z "$exact_dependents" ] || printf '%s\n' "$exact_dependents" | grep -qv '^1timetravel-engine '; then
    echo "check: in the normal tree ($label), timetravel-exact must be reached only through timetravel-engine; its dependents are:" >&2
    printf '%s\n' "${exact_dependents:-<none>}" >&2
    return 1
  fi
  echo "  $label: $BIGINT_PINNED only through timetravel-exact (reached only through timetravel-engine); no num-rational, no num-bigint 0.4"
}

# (3) the inverted query: num-rational is the only crate that depends on the 0.4
# copy (a plain dev listing would show only the direct dev edge, not this).
check_bigint_old_copy() {
  inverted="$(cargo tree -p timetravel-engine -e normal,dev --locked -i "num-bigint@0.4" --prefix depth --depth 1)" || return 1
  if ! printf '%s\n' "$inverted" | grep -q '^0num-bigint v0\.4\.'; then
    echo "check: the inverted query for num-bigint@0.4 does not find a 0.4 copy (expected under the test-only num-rational):" >&2
    printf '%s\n' "$inverted" >&2
    return 1
  fi
  others="$(printf '%s\n' "$inverted" | grep -v '^0' | grep -v '^1num-rational ' || true)"
  if [ -n "$others" ] || ! printf '%s\n' "$inverted" | grep -q '^1num-rational '; then
    echo "check: num-bigint 0.4 must be reached only through num-rational (test-only); the inverted query shows:" >&2
    printf '%s\n' "$inverted" >&2
    return 1
  fi
  echo "  num-bigint 0.4.x is reached only through num-rational (the engine's dev dependency)"
}

# (4) the contract depends on serde and serde_json and their dependencies, and
# on no num-* crate.
check_contract_tree() {
  contract_tree="$(cargo tree -p timetravel-contract -e normal --locked --prefix depth)" || return 1
  direct_deps="$(printf '%s\n' "$contract_tree" | grep '^1' || true)"
  if [ -z "$direct_deps" ] || printf '%s\n' "$direct_deps" | grep -qvE '^1(serde|serde_json) '; then
    echo "check: timetravel-contract may depend only on serde and serde_json; its direct dependencies are:" >&2
    printf '%s\n' "${direct_deps:-<none>}" >&2
    return 1
  fi
  if printf '%s\n' "$contract_tree" | grep -qE '^[0-9]+num-'; then
    echo "check: the contract's tree contains a num-* crate:" >&2
    printf '%s\n' "$contract_tree" | grep -E '^[0-9]+num-' >&2
    return 1
  fi
  echo "  timetravel-contract: serde and serde_json only, no num-* crate"
}

confinement() {
  check_bigint_source || return 1
  check_bigint_tree "engine" -p timetravel-engine || return 1
  check_bigint_tree "command line tool" -p timetravel-cli || return 1
  check_bigint_tree "bridge (wasm32)" -p timetravel-bridge --target "$RUST_WASM_TARGET" || return 1
  check_bigint_old_copy || return 1
  check_contract_tree || return 1
}

run_step 3b "dependency confinement" confinement

# ---------------------------------------------------------------------------
# Step 3c: test-data size and presence (NFR2.5, NFR8.6)
#
# All committed test data stays at or under 3,000,000 bytes (the owner raised the
# cap from 2,400,000 on 2026-12-09, for the frozen 0.6 baseline and the contract
# 0.7 fixtures; it was raised from 2,000,000 on 2026-12-08): every file under fixtures/ and every non-source file under a
# crates/*/tests/ folder. The shared matrix and the compatibility data of U2 must
# exist and be non-empty.
# ---------------------------------------------------------------------------

TEST_DATA_LIMIT_BYTES=3000000
TEST_DATA_REQUIRED="fixtures/matrix/requests.jsonl fixtures/matrix/manifest.json fixtures/compat/groups.json fixtures/compat/variants.json fixtures/compat/frozen-fixtures.sha256 fixtures/compat/outcomes-0-1.tsv fixtures/compat/outcomes-0-2.tsv fixtures/compat/generated-0-2.jsonl fixtures/compat/outcomes-0-3.tsv fixtures/compat/generated-0-3.jsonl fixtures/compat/outcomes-0-4.tsv fixtures/compat/generated-0-4.jsonl fixtures/compat/outcomes-0-5.tsv fixtures/compat/generated-0-5.jsonl fixtures/compat/outcomes-0-6.tsv fixtures/compat/generated-0-6.jsonl fixtures/compat/outcomes-0-7.tsv fixtures/compat/generated-0-7.jsonl fixtures/contract-0.6/e3-expected.tsv fixtures/contract-0.7/changes-probes-expected.tsv"

test_data_bytes() {
  { find fixtures -type f; find crates -path '*/tests/*' -type f ! -name '*.rs'; } |
    while IFS= read -r data_file; do wc -c < "$data_file"; done |
    awk '{ total += $1 } END { print total + 0 }'
}

test_data() {
  for required in $TEST_DATA_REQUIRED; do
    if [ ! -s "$required" ]; then
      echo "check: required test data $required is missing or empty." >&2
      return 1
    fi
  done
  bytes="$(test_data_bytes)"
  if [ "$bytes" -gt "$TEST_DATA_LIMIT_BYTES" ]; then
    echo "check: committed test data is $bytes bytes, over the $TEST_DATA_LIMIT_BYTES-byte limit (fixtures/ and test-data files under crates/*/tests/)." >&2
    return 1
  fi
  echo "  committed test data: $bytes bytes (limit $TEST_DATA_LIMIT_BYTES); all required files present"
}

run_step 3c "test-data size and presence" test_data

# The documented stable API of the exact crate is enough for an outside caller:
# a standalone package that depends on `timetravel-exact` alone, by path, builds
# and runs the crate's example offline (checks (a) to (d) in the script). The
# script removes its package directory, target/exact-example, when it ends.
run_step 3d "downstream example (standalone package)" bash scripts/verify-exact-example.sh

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
  # The whole engine suite and the exact crate's suite with the wide arithmetic
  # path forced (every operation tries it first); they must pass with the same
  # results as the default run. Separate invocations, each with its own build.
  test_force_wide() {
    cargo test -p timetravel-engine --features force-wide --locked || return 1
    cargo test -p timetravel-exact --features force-wide --locked
  }
  run_step 4b "tests (engine and exact, force-wide)" test_force_wide

  # Step 4c: the cross-surface matrix (NFR3.4, NFR3.6, NFR10.10). The tests are
  # marked #[ignore] so that step 4 and the coverage run never run them; this
  # step runs them by name, one test target at a time, never `--ignored` for the
  # whole workspace (which would also run the fixture-writing tests).
  #
  # The number of tests each command must pass is declared here, beside the
  # command. Cargo prints `ok. 0 passed ... filtered out` and exits 0 when a
  # filter matches nothing, so the count is what makes a renamed test, a wrong
  # filter or an empty run fail the step.
  MATRIX_TEST_COUNT=27         # the tests in crates/timetravel-cli/tests/matrix.rs: the 17 of 0.4, plus the 2 that replay the 821 requests under 0.5, the seeded ratio set against the model and the LD-3 comparison, plus the 2 that replay them under 0.6, plus the 4 that replay them under 0.7 (operation omitted and grid, each without and with "changes":[])
  MODEL_HALF_TEST="model_agrees_on_divisions_24000_and_24001"
  MODEL_HALF_TEST_COUNT=1      # that one test, selected with --exact

  # run_counted <label> <declared count> <cargo test arguments...>
  # Runs cargo test, prints its whole output, and requires cargo's success, exactly
  # one `test result:` line, and that line to read `ok. <count> passed; 0 failed`.
  run_counted() {
    counted_label="$1"; counted_declared="$2"; shift 2
    case "$counted_declared" in
      ''|*[!0-9]*|0*)
        echo "check: $counted_label: the declared test count '$counted_declared' must be a positive whole number (a count of zero would let an empty run pass)." >&2
        return 1 ;;
    esac
    counted_started=$SECONDS
    echo "  $counted_label: cargo test $* (declared count $counted_declared)"
    counted_output="$(cargo test "$@" 2>&1)"
    counted_status=$?
    printf '%s\n' "$counted_output"
    if [ "$counted_status" -ne 0 ]; then
      echo "check: $counted_label failed: cargo test $* exited with status $counted_status." >&2
      return 1
    fi
    result_lines="$(printf '%s\n' "$counted_output" | grep '^test result:' || true)"
    result_count="$(printf '%s' "$result_lines" | grep -c . || true)"
    if [ "$result_count" -ne 1 ]; then
      echo "check: $counted_label: expected exactly one 'test result:' line from cargo test $*, found $result_count." >&2
      return 1
    fi
    case "$result_lines" in
      "test result: ok. $counted_declared passed; 0 failed;"*) ;;
      *)
        echo "check: $counted_label: expected 'test result: ok. $counted_declared passed; 0 failed' from cargo test $*, got:" >&2
        echo "  $result_lines" >&2
        return 1 ;;
    esac
    echo "  [$counted_label: $counted_declared passed, took $(format_time $((SECONDS - counted_started)))]"
  }

  cross_surface_matrix() {
    run_counted "matrix (library, program, bridge; CLI half of 24,000/24,001)" "$MATRIX_TEST_COUNT" \
      -p timetravel-cli --test matrix --locked -- --ignored || return 1
    run_counted "model half of 24,000/24,001" "$MODEL_HALF_TEST_COUNT" \
      -p timetravel-engine --test reference_model --locked -- --ignored --exact "$MODEL_HALF_TEST" || return 1
  }
  run_step 4c "cross-surface matrix" cross_surface_matrix
else
  skip_step 4 "tests" "switched on at B1 checkpoint 2, when the first engine tests exist"
fi

# ---------------------------------------------------------------------------
# Step 5: coverage (exact arithmetic, engine, EngineApi, shared contract and decoder only)
# ---------------------------------------------------------------------------

if [ "$ENABLE_COVERAGE" -eq 1 ]; then
  # shellcheck disable=SC2086  # the package list is words on purpose
  run_step 5 "coverage" cargo llvm-cov test $COVERAGE_PACKAGES \
    --locked --ignore-filename-regex "$COVERAGE_IGNORE" --fail-under-lines "$COVERAGE_FLOOR"
  echo "  line coverage floor $COVERAGE_FLOOR% met; scope: exact arithmetic, engine, EngineApi, shared contract, decoder"
else
  skip_step 5 "coverage" "switched on at B1 checkpoint 2, when the first engine tests exist"
fi

total_seconds=$SECONDS
echo ""
echo "==> Step times"
printf '%s' "$STEP_TIMES"
printf '  %-4s %-40s %s (aim: about %s)\n' "" "total" "$(format_time "$total_seconds")" "$(format_time "$TIME_AIM_SECONDS")"
if [ "$total_seconds" -gt "$TIME_AIM_SECONDS" ]; then
  echo "  note: the run took longer than the aim; the slowest steps above are reported at the checkpoint (no check is dropped to save time)."
fi
echo ""
echo "check: PASSED"
