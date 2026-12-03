#!/usr/bin/env bash
# The recorded checkpoint command (Bolt 8, unit U7; performance design P3,
# NFR8.5): builds and tests the developer-only recorded-response variant of the
# viewer and compares it with live. It is a separate command, NOT part of
# scripts/check.sh (which only proves, by scripts/check-shipped-markers.sh, that
# the shipped viewer carries none of it).
#
#   bash scripts/check-recorded.sh [--repo <dir>] [--help]
#
# It needs the shipped build that scripts/check.sh leaves in dist/viewer. The
# steps, in order, each under its own hang guard:
#
#   stale-build      dist/viewer must exist and be newer than everything that feeds it:
#                    every file under crates/ (code, pages, styles, loader and worker
#                    files) and fixtures/, the Cargo and toolchain manifests, Trunk.toml,
#                    scripts/build-bridge-module.sh and scripts/tool-versions.env
#   tools            the pinned tools (scripts/tool-versions.env), and Node 22 or later
#   cli-build        cargo build --workspace --locked (the tool make-fixture.mjs runs)
#   recorded-build   the plain recorded variant, dist/viewer-recorded, with
#                    TT_RECORDED_EXTRA_DIR unset (so a value exported in a developer's
#                    shell cannot leak into it)
#   native-tests     the whole native suites of the two viewer crates with the feature on
#                    (they include the existing tests, the proof that live is unchanged)
#   clippy           the same crates, feature on, -D warnings, native and wasm32
#   marker-proof     the marker check must fail on a copy of dist/viewer with a planted
#                    string and a planted fixture name, and pass on dist/viewer itself
#   test-variant     the walkthrough's request texts (a native helper), the responses made
#                    with measure/make-fixture.mjs, dist/viewer-recorded-test (built with
#                    TT_RECORDED_EXTRA_DIR set to its own folder under target/, and the
#                    measurement hook), a build that must fail naming a bad fixture file
#                    name, and dist/viewer-recorded-broken (a set that cannot be built)
#   browser          node measure/recorded-checks.mjs (headless Chrome)
#   coverage         the line coverage of the two viewer crates with the feature on,
#                    run LAST and timed apart (reported, not gated)
#
# What it prints: each step's time as it ends; after the browser step the steps so
# far against the ten-minute aim (a measured target, never a gate: a run over it
# says so and drops nothing); then the coverage time on its own line; then the full
# elapsed time of the whole script. The same text is written to a report,
# target/check-recorded/report-<short commit>-<UTC time>.txt (nocommit outside a
# repository), whose path is on the last line. The last line says PASSED only for a
# real run: a run on the test seam ends "SEAM RUN, NOT A REAL RUN" instead.
# Every command uses --offline and --locked and no network.
#
# Hang guards: every step has a time limit, TT_RECORDED_TIMEOUT seconds (default
# 900; coverage 1800), or TT_RECORDED_TIMEOUT_<STEP> for one step (the step's name
# in capitals, hyphens as underscores, for example TT_RECORDED_TIMEOUT_NATIVE_TESTS).
# A guard that fires stops the process group the step started, fails the step and
# names it.
#
# Exit status: 0 every step ran and passed; 1 a step failed (named); 2 a usage
# error; 3 the browser steps were not run (no Chrome found, or recorded-checks.mjs
# could not observe what it claims): never a pass. The summary says "Browser
# checks: ran" or "Browser checks: not run (no Chrome found ...)".
#
# The test seam (used by scripts/test-check-recorded.sh): --repo naming a repository
# other than this one, together with TT_RECORDED_TEST_COMMANDS_FILE, a file with one
# "<step> <command>" line per step, which replaces the real commands (stale-build
# stays real). A run that used it says so and is never a real run.
# TT_RECORDED_AIM_SECONDS sets the aim (default 600). TT_VERIFY_CHROME names the
# Chrome path, as for the delivery check.
set -u

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
own_root="$(cd "$(dirname "$0")/.." && pwd)"

STEPS="stale-build tools cli-build recorded-build native-tests clippy marker-proof test-variant browser coverage"
DEFAULT_CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"

usage() {
  echo "usage: bash scripts/check-recorded.sh [--repo <dir>] [--help]"
  echo "  runs the steps: $STEPS"
  echo "  exit status: 0 passed, 1 a step failed, 2 usage error, 3 the browser steps were not run"
}

# ---------------------------------------------------------------------------
# The steps that are code in this file (run as `--run-step <name>` in the repository)
# ---------------------------------------------------------------------------

step_tools() {
  # shellcheck disable=SC1091
  . scripts/tool-versions.env
  local problems=0 text
  text="$(rustc --version 2>&1)"
  case "$text" in "rustc $RUST_TOOLCHAIN "*) ;; *) echo "tools: rustc is '$text', expected $RUST_TOOLCHAIN" >&2; problems=1 ;; esac
  text="$(trunk --version 2>&1)"
  case "$text" in "trunk $TRUNK_VERSION"*) ;; *) echo "tools: trunk is '$text', expected $TRUNK_VERSION" >&2; problems=1 ;; esac
  text="$(wasm-bindgen --version 2>&1)"
  case "$text" in *"$WASM_BINDGEN_VERSION"*) ;; *) echo "tools: wasm-bindgen is '$text', expected $WASM_BINDGEN_VERSION" >&2; problems=1 ;; esac
  text="$(cargo llvm-cov --version 2>&1)"
  case "$text" in *"$CARGO_LLVM_COV_VERSION"*) ;; *) echo "tools: cargo-llvm-cov is '$text', expected $CARGO_LLVM_COV_VERSION" >&2; problems=1 ;; esac
  text="$(node --version 2>&1)"
  case "$text" in v2[2-9].* | v[3-9][0-9].*) ;; *) echo "tools: node is '$text', Node 22 or later is needed for the browser checks" >&2; problems=1 ;; esac
  [ "$problems" -eq 0 ] && echo "  tools: rustc $RUST_TOOLCHAIN, trunk $TRUNK_VERSION, wasm-bindgen $WASM_BINDGEN_VERSION, cargo-llvm-cov $CARGO_LLVM_COV_VERSION, node $text"
  return "$problems"
}

unset_seam() { env -u TT_MARKERS_LIST_FILE -u TT_MARKERS_GRID_DIR -u TT_MARKERS_VIEWER_DIR "$@"; }

step_marker_proof() {
  local scratch="target/check-recorded/marker-proof" out status
  rm -rf "$scratch"
  mkdir -p "$scratch"
  cp -R dist/viewer "$scratch/viewer" || return 1
  printf '%s\n' "a planted RECORDED RESPONSE string" >"$scratch/viewer/planted-string.txt"
  printf '%s\n' "a planted fixture name: bars-5-to-8" >"$scratch/viewer/planted-name.txt"
  out="$(unset_seam bash scripts/check-shipped-markers.sh "$scratch/viewer" 2>&1)"
  status=$?
  if [ "$status" -ne 1 ]; then
    echo "marker-proof: the marker check did not fail on the planted copy (status $status): it proves nothing" >&2
    return 1
  fi
  for wanted in "RECORDED RESPONSE" "planted-string.txt" "bars-5-to-8" "planted-name.txt"; do
    case "$out" in
      *"$wanted"*) ;;
      *) echo "marker-proof: the failure did not name $wanted:" >&2; echo "$out" >&2; return 1 ;;
    esac
  done
  unset_seam bash scripts/check-shipped-markers.sh dist/viewer || return 1
  echo "  marker-proof: the check fails naming both the planted string and the planted fixture name, and passes on dist/viewer"
}

step_test_variant() {
  local requests="target/recorded-test/requests" extra="target/recorded-test/extra" bad="target/recorded-test/bad-name-extra" broken="target/recorded-test/broken-extra"
  local abs_extra abs_bad abs_broken out
  rm -rf "$extra" "$bad" "$broken" "$requests"
  mkdir -p "$extra" "$bad" "$broken"
  abs_extra="$PWD/$extra"
  abs_bad="$PWD/$bad"
  abs_broken="$PWD/$broken"
  echo "  the walkthrough's request texts (a native helper, written under $requests):"
  cargo test -p timetravel-viewer-core --features recorded --locked --offline --test recorded_requests_helper -- --ignored || return 1
  echo "  the responses, made with measure/make-fixture.mjs from the exact requests:"
  node measure/make-fixture.mjs range-1000-first-window "Test-time response: the first window (bars 1 to 119, rows 2 to 6) of a 1,000-bar grid." --request-file "$requests/range-1000-first-window.request.json" --out "$extra" || return 1
  node measure/make-fixture.mjs range-1000-around-bar-500 "Test-time response: the window around bar 500 (bars 442 to 560)." --request-file "$requests/range-1000-around-bar-500.request.json" --out "$extra" || return 1
  node measure/make-fixture.mjs range-1000-pin-bar-3 "Test-time response: the pinned tile of bar 3." --request-file "$requests/range-1000-pin-bar-3.request.json" --out "$extra" || return 1
  node measure/make-fixture.mjs range-1000-pin-bar-500 "Test-time response: the pinned tile of bar 500." --request-file "$requests/range-1000-pin-bar-500.request.json" --out "$extra" || return 1
  echo "  a build with a bad fixture file name must fail naming the file (TT_RECORDED_EXTRA_DIR=$abs_bad):"
  cp fixtures/grid/two-bar-divisions-2-6.json "$bad/Bad_Name.json" || return 1
  out="$(TT_RECORDED_EXTRA_DIR="$abs_bad" cargo build -p timetravel-viewer --features recorded --locked --offline 2>&1)"
  case "$out" in
    *"Bad_Name.json"*"name rejected"*) echo "    it failed, naming Bad_Name.json" ;;
    *) echo "the build with a bad file name did not fail naming the file:" >&2; echo "$out" | tail -n 8 >&2; return 1 ;;
  esac
  echo "  the test variant (TT_RECORDED_EXTRA_DIR=$abs_extra), into dist/viewer-recorded-test:"
  TT_RECORDED_EXTRA_DIR="$abs_extra" trunk build --release --offline --locked --features recorded,measure --dist dist/viewer-recorded-test --html-output index.html crates/timetravel-viewer/index-recorded.html || return 1
  echo "  the broken-set variant (a duplicate of a committed fixture, TT_RECORDED_EXTRA_DIR=$abs_broken), into dist/viewer-recorded-broken:"
  cp fixtures/grid/two-bar-divisions-2-6.json "$broken/duplicate-of-two-bar.json" || return 1
  TT_RECORDED_EXTRA_DIR="$abs_broken" trunk build --release --offline --locked --features recorded --dist dist/viewer-recorded-broken --html-output index.html crates/timetravel-viewer/index-recorded.html || return 1
}

if [ "${1:-}" = "--run-step" ]; then
  name="${2:-}"
  repo_dir="${3:-}"
  cd "$repo_dir" || exit 1
  case "$name" in
    tools) step_tools ;;
    marker-proof) step_marker_proof ;;
    test-variant) step_test_variant ;;
    *) echo "check-recorded: no such internal step: $name" >&2; exit 2 ;;
  esac
  exit $?
fi

# ---------------------------------------------------------------------------
# Arguments
# ---------------------------------------------------------------------------

repo="$own_root"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --help | -h) usage; exit 0 ;;
    --repo)
      if [ "$#" -lt 2 ]; then echo "check-recorded: --repo needs a folder" >&2; usage >&2; exit 2; fi
      repo="$(cd "$2" 2>/dev/null && pwd)" || { echo "check-recorded: $2 is not a folder" >&2; exit 2; }
      shift 2
      ;;
    *) echo "check-recorded: unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
done

seam=no
commands_file="${TT_RECORDED_TEST_COMMANDS_FILE:-}"
if [ -n "$commands_file" ]; then
  if [ "$repo" = "$own_root" ]; then
    echo "check-recorded: the test seam (TT_RECORDED_TEST_COMMANDS_FILE) is honoured only with --repo naming another repository" >&2
    exit 2
  fi
  [ -r "$commands_file" ] || { echo "check-recorded: cannot read $commands_file" >&2; exit 2; }
  seam=yes
fi

aim="${TT_RECORDED_AIM_SECONDS:-600}"
chrome_path="${TT_VERIFY_CHROME:-$DEFAULT_CHROME}"
report_dir="$repo/target/check-recorded"
logs="$report_dir/logs"
mkdir -p "$logs" || { echo "check-recorded: cannot make $report_dir" >&2; exit 2; }
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
commit=""
# Only a repository whose own top folder is $repo names the commit (a scratch
# folder inside another repository must not borrow that one's commit).
if [ -z "$(git -C "$repo" rev-parse --show-prefix 2>/dev/null)" ]; then
  commit="$(git -C "$repo" rev-parse --short HEAD 2>/dev/null)"
fi
[ -n "$commit" ] || commit=nocommit
report="$report_dir/report-$commit-$stamp.txt"
: >"$report"

say() {
  printf '%s\n' "$*"
  printf '%s\n' "$*" >>"$report"
}

format_time() { printf '%dm %02ds' $(($1 / 60)) $(($1 % 60)); }

# ---------------------------------------------------------------------------
# Process groups: start, wait with a hang guard, stop (the pattern of
# scripts/verify-clean-checkout.sh)
# ---------------------------------------------------------------------------

own_pgid="$(ps -o pgid= -p $$ 2>/dev/null | tr -d ' ')"
ACTIVE_PGID=""
GUARD_FIRED=no
GUARD_STATUS=0

group_alive() { kill -0 -- "-$1" 2>/dev/null; }

stop_group() { # <pgid>: TERM, then KILL after ten seconds; never this script's own group
  local pgid=${1:-} tries=0
  [ -n "$pgid" ] || return 0
  case "$pgid" in *[!0-9]* | 0 | 1) return 1 ;; esac
  [ "$pgid" != "$own_pgid" ] || return 1
  group_alive "$pgid" || return 0
  kill -TERM -- "-$pgid" 2>/dev/null
  while group_alive "$pgid" && [ $tries -lt 50 ]; do
    sleep 0.2
    tries=$((tries + 1))
  done
  if group_alive "$pgid"; then
    kill -KILL -- "-$pgid" 2>/dev/null
    sleep 0.5
  fi
  ! group_alive "$pgid"
}

# The traps below run this function.
# shellcheck disable=SC2329
on_exit() {
  stop_group "$ACTIVE_PGID"
  ACTIVE_PGID=""
}
trap on_exit EXIT
# shellcheck disable=SC2329
interrupted() { say ""; say "interrupted by $1: stopping what this run started"; on_exit; exit "$2"; }
trap 'interrupted TERM 143' TERM
trap 'interrupted INT 130' INT
trap 'interrupted HUP 129' HUP

# run_guarded <step> <seconds> <command>: runs the command in its own process
# group in the repository, output in logs/<step>.out and .err, to its end or to
# the guard. Sets GUARD_STATUS and GUARD_FIRED.
run_guarded() {
  local name=$1 limit=$2 cmd=$3 started=$SECONDS pid
  local status="$logs/$name.status"
  GUARD_FIRED=no
  GUARD_STATUS=126
  rm -f "$status" "$status.tmp"
  pid="$(
    set -m
    cd "$repo" || exit 1
    (
      bash -c "$cmd" >"$logs/$name.out" 2>"$logs/$name.err" </dev/null
      echo $? >"$status.tmp"
      mv "$status.tmp" "$status"
    ) >/dev/null 2>&1 &
    echo $!
  )"
  [ -n "$pid" ] || return 0
  ACTIVE_PGID=$pid
  while [ ! -e "$status" ] && group_alive "$ACTIVE_PGID"; do
    if [ $((SECONDS - started)) -ge "$limit" ]; then
      GUARD_FIRED=yes
      stop_group "$ACTIVE_PGID"
      break
    fi
    sleep 0.2
  done
  if [ -e "$status" ]; then GUARD_STATUS="$(cat "$status")"; else GUARD_STATUS=143; fi
  stop_group "$ACTIVE_PGID"
  ACTIVE_PGID=""
}

show_tails() { # <step>
  local name=$1
  if [ -s "$logs/$name.err" ]; then say "    last lines of standard error ($logs/$name.err):"; tail -n 15 "$logs/$name.err" | sed 's/^/      /'; fi
  if [ -s "$logs/$name.out" ]; then say "    last lines of standard output ($logs/$name.out):"; tail -n 15 "$logs/$name.out" | sed 's/^/      /'; fi
}

limit_of() { # <step>
  local step=$1 variable value
  variable="TT_RECORDED_TIMEOUT_$(printf '%s' "$step" | tr 'a-z-' 'A-Z_')"
  value="$(printenv "$variable" 2>/dev/null)"
  [ -n "$value" ] || value="${TT_RECORDED_TIMEOUT:-}"
  if [ -z "$value" ]; then
    case "$step" in coverage) value=1800 ;; *) value=900 ;; esac
  fi
  printf '%s' "$value"
}

# The real command of a step, run in the repository.
real_command() { # <step>
  case "$1" in
    tools) printf 'bash %s --run-step tools %s' "$self" "$repo" ;;
    cli-build) printf 'cargo build --workspace --locked --offline' ;;
    recorded-build) printf 'env -u TT_RECORDED_EXTRA_DIR trunk build --release --offline --locked --features recorded --dist dist/viewer-recorded --html-output index.html crates/timetravel-viewer/index-recorded.html' ;;
    native-tests) printf 'cargo test -p timetravel-viewer-core -p timetravel-viewer --features recorded --locked --offline' ;;
    clippy) printf 'cargo clippy -p timetravel-viewer-core -p timetravel-viewer --all-targets --locked --offline --features recorded -- -D warnings && cargo clippy -p timetravel-viewer --target wasm32-unknown-unknown --features recorded --locked --offline -- -D warnings' ;;
    marker-proof) printf 'bash %s --run-step marker-proof %s' "$self" "$repo" ;;
    test-variant) printf 'bash %s --run-step test-variant %s' "$self" "$repo" ;;
    browser) printf 'node measure/recorded-checks.mjs --max-minutes 12' ;;
    coverage) printf 'cargo llvm-cov -p timetravel-viewer-core -p timetravel-viewer --features recorded --locked --offline --summary-only' ;;
  esac
}

command_of() { # <step>: the seam's command when the test seam is in use
  if [ "$seam" = yes ]; then
    local line
    line="$(grep "^$1 " "$commands_file" | head -n 1)"
    [ -n "$line" ] && printf '%s' "${line#"$1" }"
    return 0
  fi
  real_command "$1"
}

# ---------------------------------------------------------------------------
# The run
# ---------------------------------------------------------------------------

say "check-recorded: the recorded-response variant (Bolt 8, U7), repository $repo"
if [ "$seam" = yes ]; then
  say "  test seam in use: the step commands come from $commands_file; this is not a real run"
fi
say "  TT_RECORDED_EXTRA_DIR in this shell: ${TT_RECORDED_EXTRA_DIR-unset} (the plain recorded build runs under env -u; only the test variants set it, to their own folders under target/)"

TIMES=""
STEPS_TOTAL=0
BROWSER=ran

record() { TIMES="$TIMES$1 $2 $3
"; }

fail_run() { # <step> <why>
  say ""
  say "check-recorded: FAILED at step $1: $2"
  say "  step times so far:"
  printf '%s' "$TIMES" | while read -r n s t; do [ -n "$n" ] && say "    $n: $t ($s s)"; done
  say "  full elapsed: $(format_time "$SECONDS") ($SECONDS s)"
  say "  report: $report"
  exit 1
}

# Step 1: stale-build (always real).
step_started=$SECONDS
say ""
say "==> step stale-build"
if [ ! -f "$repo/dist/viewer/index.html" ]; then
  fail_run stale-build "dist/viewer is missing: run 'bash scripts/check.sh' first (it builds the shipped viewer this command compares with)"
fi
newer=""
for input in crates fixtures Cargo.toml Cargo.lock Trunk.toml rust-toolchain.toml scripts/build-bridge-module.sh scripts/tool-versions.env; do
  [ -e "$repo/$input" ] || continue
  newer="$(find "$repo/$input" -type f -newer "$repo/dist/viewer/index.html" 2>/dev/null | head -n 1)"
  [ -z "$newer" ] || break
done
if [ -n "$newer" ]; then
  fail_run stale-build "dist/viewer is older than what feeds it (for example ${newer#"$repo"/}): run 'bash scripts/check.sh' first to rebuild it"
fi
elapsed=$((SECONDS - step_started))
say "  step stale-build: ok ($elapsed s)"
record stale-build "$elapsed" ok
STEPS_TOTAL=$((STEPS_TOTAL + elapsed))

for step in tools cli-build recorded-build native-tests clippy marker-proof test-variant browser coverage; do
  if [ "$seam" = yes ] && ! grep -q "^$step " "$commands_file"; then
    say ""
    say "==> step $step: not in the test seam's list, skipped"
    continue
  fi
  if [ "$step" = coverage ]; then
    say ""
    say "==> steps before coverage: $(format_time "$STEPS_TOTAL") ($STEPS_TOTAL s) against the ten-minute aim ($aim s)"
    if [ "$STEPS_TOTAL" -gt "$aim" ]; then
      say "    over the aim by $((STEPS_TOTAL - aim)) s (a measured target, never a gate; nothing is dropped)"
    else
      say "    within the aim"
    fi
  fi
  if [ "$step" = browser ] && [ ! -x "$chrome_path" ]; then
    say ""
    say "==> step browser: not run (no Chrome found at $chrome_path; set TT_VERIFY_CHROME to a Chrome executable)"
    BROWSER="not run (no Chrome found at $chrome_path)"
    record browser 0 "not run"
    continue
  fi
  cmd="$(command_of "$step")"
  limit="$(limit_of "$step")"
  say ""
  say "==> step $step"
  say "  command: $cmd"
  say "  hang guard: $limit s (TT_RECORDED_TIMEOUT_$(printf '%s' "$step" | tr 'a-z-' 'A-Z_'))"
  step_started=$SECONDS
  # Only the test variant sets TT_RECORDED_EXTRA_DIR (to its own folder under
  # target/); every other step runs with it unset, so a value left in a
  # developer's shell cannot reach the plain build or the native suites.
  case "$step" in
    test-variant) run_cmd="export TT_RECORDED_EXTRA_DIR='$repo/target/recorded-test/extra'; $cmd" ;;
    *) run_cmd="unset TT_RECORDED_EXTRA_DIR; $cmd" ;;
  esac
  run_guarded "$step" "$limit" "$run_cmd"
  elapsed=$((SECONDS - step_started))
  if [ "$GUARD_FIRED" = yes ]; then
    show_tails "$step"
    record "$step" "$elapsed" "hang guard"
    fail_run "$step" "the hang guard fired: $step did not finish within $limit s and was stopped (change the limit with TT_RECORDED_TIMEOUT_$(printf '%s' "$step" | tr 'a-z-' 'A-Z_'))"
  fi
  if [ "$step" = browser ] && [ "$GUARD_STATUS" -eq 3 ]; then
    show_tails "$step"
    say "  step browser: not run, exit status 3 ($elapsed s): recorded-checks.mjs could not observe what it claims"
    BROWSER="not run (recorded-checks.mjs exit status 3, see $logs/browser.out)"
    record browser "$elapsed" "not run"
    STEPS_TOTAL=$((STEPS_TOTAL + elapsed))
    continue
  fi
  if [ "$GUARD_STATUS" -ne 0 ]; then
    show_tails "$step"
    record "$step" "$elapsed" FAILED
    fail_run "$step" "the command ended with status $GUARD_STATUS (logs: $logs/$step.out, $logs/$step.err)"
  fi
  tail -n 6 "$logs/$step.out" | sed 's/^/    /' | while IFS= read -r line; do say "$line"; done
  if [ "$step" = coverage ]; then
    say "  coverage: ok in $(format_time "$elapsed") ($elapsed s), timed apart: it is not counted against the aim"
  else
    say "  step $step: ok ($(format_time "$elapsed"), $elapsed s)"
    STEPS_TOTAL=$((STEPS_TOTAL + elapsed))
  fi
  record "$step" "$elapsed" ok
done

say ""
say "==> summary"
printf '%s' "$TIMES" | while read -r n s t; do [ -n "$n" ] && say "  $n: $t ($s s)"; done
say "  steps before coverage: $(format_time "$STEPS_TOTAL") against the ten-minute aim of $aim s"
say "  full elapsed time of the whole script: $(format_time "$SECONDS") ($SECONDS s)"
say "  Browser checks: $BROWSER"
if [ "$seam" = yes ]; then say "  (a test seam was used: not a real run)"; fi
say "  report: $report"
if [ "$BROWSER" != ran ]; then
  say "check-recorded: NOT RUN: the browser steps were not run (exit 3, never a pass) - report: $report"
  exit 3
fi
if [ "$seam" = yes ]; then
  say "check-recorded: SEAM RUN, NOT A REAL RUN - report: $report"
  exit 0
fi
say "check-recorded: PASSED - report: $report"
exit 0
