#!/usr/bin/env bash
# The tests of the pure parts of scripts/check-recorded.sh, the recorded
# checkpoint command (Bolt 8, unit U7; performance design P3, NFR8.5). Run by
# hand and at the Bolt checkpoint; NOT run by scripts/check.sh (NFR8.1).
#
#   bash scripts/test-check-recorded.sh
#
# What the script under test does: it runs its steps in order, in the
# repository it is given with --repo (its own by default):
#
#   stale-build  dist/viewer must exist and be newer than every file under
#                crates/; otherwise it stops at once and names `bash scripts/check.sh`
#   tools        the pinned tools (scripts/tool-versions.env)
#   cli-build, recorded-build (TT_RECORDED_EXTRA_DIR unset), native-tests,
#   clippy, marker-proof, test-variant (TT_RECORDED_EXTRA_DIR set to a folder
#   under target/), browser, and last coverage
#
# It prints each step's time, the steps so far against the ten-minute aim, the
# coverage time on its own line and the full elapsed time; writes a report under
# target/check-recorded/; and exits 0 (all steps ran and passed), 1 (a step
# failed, named), 2 (usage error) or 3 (the browser steps were not run: no
# Chrome; never a pass). A step that hangs is stopped by a guard
# (TT_RECORDED_TIMEOUT, default 900 seconds, or TT_RECORDED_TIMEOUT_<STEP>).
#
# The test seam (documented in the script's header): --repo naming a repository
# other than its own, together with TT_RECORDED_TEST_COMMANDS_FILE, a file with
# one "<step> <command>" line per step. A run that used the seam says so and is
# never a real run. TT_RECORDED_AIM_SECONDS sets the aim (default 600).
# TT_VERIFY_CHROME names the Chrome path, as for the delivery check. Each case
# builds a scratch repository under target/recorded-tests/; no build, no Chrome,
# no network.
#
# Exit status: 0 when every case passes, 1 otherwise. TT_KEEP_TESTS=1 keeps the
# scratch folder (target/recorded-tests/run-<pid>).
#
# NOTE: every here-document in this file stays under 500 bytes (a longer one
# never finishes on the reference machine's bash 5.2.37).
set -u

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
sut="$here/check-recorded.sh"
sandbox="$root/target/recorded-tests/run-$$"

# What the developer's shell exports must not leak into the cases.
unset TT_RECORDED_EXTRA_DIR TT_RECORDED_TEST_COMMANDS_FILE TT_RECORDED_TIMEOUT TT_RECORDED_AIM_SECONDS TT_VERIFY_CHROME
for leaked in $(env | sed -n 's/^\(TT_RECORDED_TIMEOUT_[A-Z_]*\)=.*/\1/p'); do unset "$leaked"; done

passed=0
failed=0
failures=""

ok() { passed=$((passed + 1)); echo "  ok    $1"; }
bad() { failed=$((failed + 1)); failures="$failures
  - $1"; echo "  FAIL  $1: $2"; }

STEPS="stale-build tools cli-build recorded-build native-tests clippy marker-proof test-variant browser coverage"

# Everything that feeds dist/viewer, one file for each input class (relative to the
# repository): the crates (code, pages, styles, the loader and worker files), the
# fixtures of both folders, the manifests and the build files.
INPUTS="crates/demo/src/lib.rs
crates/timetravel-viewer/index.html
crates/timetravel-viewer/index-recorded.html
crates/timetravel-viewer/style-recorded.css
crates/timetravel-viewer/bridge-loader.js
crates/timetravel-viewer/bridge-worker.js
fixtures/grid/a-grid-fixture.json
fixtures/viewer/a-viewer-fixture.json
Cargo.toml
Cargo.lock
Trunk.toml
rust-toolchain.toml
scripts/build-bridge-module.sh
scripts/tool-versions.env"

# A scratch repository: a source file, a built viewer newer than it, and the
# stub commands (each records that it ran in trace.txt).
new_repo() { # <name>; sets $repo, $trace, $commands
  repo="$sandbox/$1/repo"
  trace="$sandbox/$1/trace.txt"
  commands="$sandbox/$1/commands.txt"
  mkdir -p "$repo/crates/demo/src" "$repo/dist/viewer" "$repo/scripts"
  printf '%s\n' "<html></html>" >"$repo/dist/viewer/index.html"
  local rel
  for rel in $INPUTS; do
    mkdir -p "$repo/$(dirname "$rel")"
    printf '%s\n' "x" >"$repo/$rel"
  done
  printf '%s\n' "RUST_VERSION=9.9.9" >"$repo/scripts/tool-versions.env"
  for rel in $INPUTS; do touch -t 202001010000 "$repo/$rel"; done
  : >"$trace"
  : >"$commands"
  for step in $STEPS; do
    printf '%s echo %s >>%s\n' "$step" "$step" "$trace" >>"$commands"
  done
}

# set_command <step> <command...>: replaces a step's stub command.
set_command() {
  local step="$1"
  shift
  grep -v "^$step " "$commands" >"$commands.new"
  printf '%s %s\n' "$step" "$*" >>"$commands.new"
  mv "$commands.new" "$commands"
}

# run: the script under test against the scratch repository.
run() {
  out="$(TT_RECORDED_TEST_COMMANDS_FILE="$commands" TT_VERIFY_CHROME="${chrome:-/nonexistent/chrome}" bash "$sut" --repo "$repo" 2>&1)"
  status=$?
}

fake_chrome() { # makes an executable that stands in for Chrome; sets $chrome
  chrome="$sandbox/fake-chrome"
  printf '%s\n' "#!/bin/sh" "exit 0" >"$chrome"
  chmod 755 "$chrome"
}

expect_status() { # <name> <wanted status>
  if [ "$status" -eq "$2" ]; then return 0; fi
  bad "$1" "exit status $status, wanted $2 (output: $(echo "$out" | head -4 | tr '\n' ' '))"
  return 1
}

contains() { # <name> <text that must be in $out>
  case "$out" in
    *"$2"*) return 0 ;;
  esac
  bad "$1" "the output does not say: $2 (output: $(echo "$out" | head -6 | tr '\n' ' '))"
  return 1
}

echo "check-recorded.sh tests (scratch: ${sandbox#"$root"/})"
fake_chrome_dir="$sandbox"
mkdir -p "$fake_chrome_dir"
unset chrome

# ---------------------------------------------------------------------------
# Usage
# ---------------------------------------------------------------------------
new_repo usage
out="$(bash "$sut" --nope 2>&1)"
status=$?
if expect_status "an unknown option is a usage error" 2 && contains "an unknown option is a usage error" "usage"; then
  ok "an unknown option is a usage error (exit 2) that prints the usage"
fi

out="$(bash "$sut" --help 2>&1)"
status=$?
if expect_status "--help prints the usage and passes" 0 && contains "--help prints the usage" "usage"; then
  ok "--help prints the usage and exits 0"
fi

# ---------------------------------------------------------------------------
# The first step: dist/viewer must be there and fresh
# ---------------------------------------------------------------------------
new_repo missing-dist
rm -r "$repo/dist"
run
if expect_status "a missing dist/viewer fails" 1 && contains "a missing dist/viewer" "bash scripts/check.sh" && contains "a missing dist/viewer" "stale-build"; then
  if [ ! -s "$trace" ]; then
    ok "a missing dist/viewer fails at the first step, naming bash scripts/check.sh, and runs nothing else"
  else
    bad "a missing dist/viewer" "a later step ran: $(tr '\n' ' ' <"$trace")"
  fi
fi

new_repo stale-dist
touch -t 202001010000 "$repo/dist/viewer/index.html"
touch -t 202101010000 "$repo/crates/demo/src/lib.rs"
run
if expect_status "a stale dist/viewer fails" 1 && contains "a stale dist/viewer" "bash scripts/check.sh" && contains "a stale dist/viewer" "stale-build"; then
  if [ ! -s "$trace" ]; then
    ok "a dist/viewer older than a source file fails at the first step, naming bash scripts/check.sh"
  else
    bad "a stale dist/viewer" "a later step ran: $(tr '\n' ' ' <"$trace")"
  fi
fi

# Every input class of dist/viewer makes it stale when it is newer, and the
# message names the file.
stale_n=0
for rel in $INPUTS; do
  stale_n=$((stale_n + 1))
  new_repo "stale-input-$stale_n"
  touch -t 202001010000 "$repo/dist/viewer/index.html"
  touch -t 202101010000 "$repo/$rel"
  run
  if expect_status "a newer $rel makes dist/viewer stale" 1 && contains "a newer $rel" "$rel" && contains "a newer $rel" "bash scripts/check.sh"; then
    if [ ! -s "$trace" ]; then
      ok "a $rel newer than dist/viewer makes it stale: the first step fails naming the file"
    else
      bad "a newer $rel" "a later step ran: $(tr '\n' ' ' <"$trace")"
    fi
  fi
done

new_repo not-stale
fake_chrome
run
if expect_status "a viewer newer than every input is not stale" 0; then
  ok "a dist/viewer newer than every input is fresh (the first step passes)"
fi

# ---------------------------------------------------------------------------
# A full run
# ---------------------------------------------------------------------------
new_repo full-run
fake_chrome
run
if expect_status "a full run with Chrome passes" 0; then
  order="$(tr '\n' ' ' <"$trace")"
  if [ "$order" = "tools cli-build recorded-build native-tests clippy marker-proof test-variant browser coverage " ] || [ "$order" = "stale-build tools cli-build recorded-build native-tests clippy marker-proof test-variant browser coverage " ]; then
    ok "every step runs, in order, and coverage is last"
  else
    bad "a full run" "the steps ran in this order: $order"
  fi
  contains "a full run says the browser ran" "Browser checks: ran" && ok "the summary says the browser checks ran"
  contains "a full run names the aim" "ten-minute aim" && ok "the steps are reported against the ten-minute aim"
  contains "a full run times coverage apart" "coverage" && contains "a full run times the whole script" "full elapsed" && ok "the coverage time and the full elapsed time are reported"
  # The report is named by commit and UTC time, once, and its path is on the last line.
  reports="$(find "$repo/target/check-recorded" -maxdepth 1 -type f -name 'report*' 2>/dev/null)"
  case "$reports" in
    *"
"*) bad "a report is written" "more than one report file: $reports" ;;
    "") bad "a report is written" "nothing under $repo/target/check-recorded/" ;;
    *)
      name="$(basename "$reports")"
      case "$name" in
        report-nocommit-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]T[0-9][0-9][0-9][0-9][0-9][0-9]Z.txt)
          ok "the report is named report-<commit>-<UTC time>.txt ($name; this scratch repository has no commit), and it is the only one"
          ;;
        *) bad "the report name" "$name is not report-<commit>-<UTC time>.txt" ;;
      esac
      last="$(printf '%s\n' "$out" | tail -n 1)"
      case "$last" in
        *"$reports"*) ok "the last line prints the report's path" ;;
        *) bad "the last line" "it does not print $reports: $last" ;;
      esac
      if grep -q "check-recorded: SEAM RUN" "$reports"; then
        ok "the report file holds the same final verdict"
      else
        bad "the report file" "it lacks the final verdict line"
      fi
      ;;
  esac
  # A run on the test seam never ends looking like a real pass.
  case "$out" in
    *"check-recorded: PASSED"*) bad "a seam run is not a pass" "the output says check-recorded: PASSED" ;;
    *) ok "a seam run never says check-recorded: PASSED" ;;
  esac
  last="$(printf '%s\n' "$out" | tail -n 1)"
  case "$last" in
    "check-recorded: SEAM RUN, NOT A REAL RUN"*) ok "a seam run ends with 'check-recorded: SEAM RUN, NOT A REAL RUN'" ;;
    *) bad "a seam run's last line" "it is: $last" ;;
  esac
fi

new_repo report-commit
fake_chrome
git -C "$repo" init -q
git -C "$repo" add crates scripts
git -C "$repo" -c user.name=test -c user.email=test@example.com commit -q -m "scratch" --no-gpg-sign
short="$(git -C "$repo" rev-parse --short HEAD)"
# The commit left dist/viewer older than nothing: touch it so it is fresh.
touch "$repo/dist/viewer/index.html"
run
if expect_status "a run in a repository with a commit passes" 0; then
  reports="$(find "$repo/target/check-recorded" -maxdepth 1 -type f -name 'report*' 2>/dev/null)"
  case "$(basename "$reports")" in
    "report-$short-"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]T[0-9][0-9][0-9][0-9][0-9][0-9]Z.txt)
      ok "the report is named by the short commit ($short) and the UTC time" ;;
    *) bad "the report name with a commit" "$reports does not carry $short" ;;
  esac
fi

new_repo over-the-aim
fake_chrome
set_command browser "sleep 2"
TT_RECORDED_AIM_SECONDS=1
export TT_RECORDED_AIM_SECONDS
run
unset TT_RECORDED_AIM_SECONDS
if expect_status "a run over the aim still passes" 0 && contains "a run over the aim says so" "over the"; then
  ok "a run over the ten-minute aim says so and still passes (a measured target, never a gate)"
fi

# ---------------------------------------------------------------------------
# No Chrome: the browser steps are not run, never a pass
# ---------------------------------------------------------------------------
new_repo no-chrome
unset chrome
run
if expect_status "no Chrome is exit 3" 3 && contains "no Chrome is not run" "Browser checks: not run (no Chrome found"; then
  if grep -q "coverage" "$trace" && grep -q "native-tests" "$trace" && ! grep -q "browser" "$trace"; then
    ok "no Chrome: the browser steps are 'not run' (exit 3), the native steps and coverage still ran"
  else
    bad "no Chrome" "the steps that ran: $(tr '\n' ' ' <"$trace")"
  fi
fi

# ---------------------------------------------------------------------------
# A failing step stops the script and is named
# ---------------------------------------------------------------------------
new_repo failing-step
fake_chrome
set_command native-tests "exit 7"
run
if expect_status "a failing step fails the script" 1 && contains "a failing step is named" "native-tests"; then
  if grep -q "clippy" "$trace" || grep -q "coverage" "$trace"; then
    bad "a failing step" "a later step ran: $(tr '\n' ' ' <"$trace")"
  else
    ok "a failing step stops the script, which names the step (exit 1)"
  fi
fi

# ---------------------------------------------------------------------------
# The hang guard
# ---------------------------------------------------------------------------
new_repo hang-guard
fake_chrome
set_command browser "sleep 30"
TT_RECORDED_TIMEOUT_BROWSER=1
export TT_RECORDED_TIMEOUT_BROWSER
started="$(date +%s)"
run
unset TT_RECORDED_TIMEOUT_BROWSER
elapsed=$(($(date +%s) - started))
if expect_status "a hung step is stopped by its guard" 1 && contains "a hung step is named" "browser"; then
  if [ "$elapsed" -lt 20 ]; then
    ok "a browser step that hangs is stopped by its guard (1 second here), the step is named, exit 1"
  else
    bad "the hang guard" "it took $elapsed seconds"
  fi
fi

# ---------------------------------------------------------------------------
# TT_RECORDED_EXTRA_DIR cannot leak into the plain build
# ---------------------------------------------------------------------------
new_repo extra-dir
fake_chrome
set_command recorded-build "echo recorded-build=\${TT_RECORDED_EXTRA_DIR-unset} >>$sandbox/extra-dir/env.txt"
set_command test-variant "echo test-variant=\${TT_RECORDED_EXTRA_DIR-unset} >>$sandbox/extra-dir/env.txt"
TT_RECORDED_EXTRA_DIR=/leaked/from/the/shell
export TT_RECORDED_EXTRA_DIR
run
unset TT_RECORDED_EXTRA_DIR
if expect_status "the extra folder does not leak" 0; then
  plain="$(grep '^recorded-build=' "$sandbox/extra-dir/env.txt" 2>/dev/null)"
  variant="$(grep '^test-variant=' "$sandbox/extra-dir/env.txt" 2>/dev/null)"
  case "$variant" in
    "test-variant=unset" | "test-variant=/leaked/from/the/shell" | "") variant_ok=no ;;
    *) variant_ok=yes ;;
  esac
  if [ "$plain" = "recorded-build=unset" ] && [ "$variant_ok" = yes ]; then
    ok "the plain recorded build runs with TT_RECORDED_EXTRA_DIR unset; only the test variant sets it (to its own folder)"
  else
    bad "the extra folder" "plain: '$plain', variant: '$variant'"
  fi
fi

# ---------------------------------------------------------------------------
# A run that used the seam says so
# ---------------------------------------------------------------------------
new_repo seam
fake_chrome
run
contains "the seam is announced" "test seam" && ok "a run that used the test seam says so (it is never a real run)"

echo
if [ "${TT_KEEP_TESTS:-}" != "1" ]; then rm -rf "$sandbox"; fi
echo "check-recorded.sh tests: $passed passed, $failed failed"
if [ "$failed" -gt 0 ]; then
  echo "failed:$failures"
  exit 1
fi
exit 0
