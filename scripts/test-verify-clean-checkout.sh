#!/usr/bin/env bash
# The tests of scripts/verify-clean-checkout.sh, the delivery check (Bolt 7,
# unit U8). Run by hand and at the Bolt checkpoint; NOT run by scripts/check.sh,
# so the pre-merge command and its time aim are untouched (NFR8.1).
#
#   bash scripts/test-verify-clean-checkout.sh
#
# What it does. Each case builds a tiny scratch git repository under
# target/verify-tests/ (a README with marked command blocks, a Trunk.toml, a
# tool-versions file, stub commands and a stub browser smoke) and runs the real
# delivery script against it with --repo. The cases need no network, no Chrome
# and no real build: the tools on PATH (rustc, cargo, rustup, trunk,
# wasm-bindgen) are stubs in the scratch folder, and the five delivery commands
# are stubs named by the script's test seam.
#
# The test seam (documented in the script's header): the environment variable
# TT_VERIFY_TEST_COMMANDS_FILE names a file with one "<step name> <command>" line
# per delivery step. The script honours it only together with --repo naming a
# repository other than its own, and a run that used it is never "Full run: yes",
# so it cannot produce the evidence AC6.1.5 needs. The other variables used here
# are the script's own documented settings: TT_VERIFY_CHROME (the Chrome path),
# TT_VERIFY_MIN_FREE_GB (the free-disk minimum) and TT_VERIFY_<STEP>_TIMEOUT
# (the hang guards).
#
# Cases (each one a named check of one behaviour; see the list at the end).
#
# Exit status: 0 when every case passes, 1 otherwise. TT_KEEP_TESTS=1 keeps the
# scratch folder (target/verify-tests/run-<pid>) for inspection.
set -u

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
sut="$here/verify-clean-checkout.sh"
sandbox="$root/target/verify-tests/run-$$"

# What the developer's shell exports must not leak into the cases.
unset RUSTFLAGS CARGO_TARGET_DIR CARGO_ENCODED_RUSTFLAGS TT_VERIFY_TEST_COMMANDS_FILE TT_VERIFY_CHROME
for leaked in $(env | sed -n 's/^\(CARGO_BUILD_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$leaked"; done

# ---------------------------------------------------------------------------
# Small helpers
# ---------------------------------------------------------------------------

put() { # <path> <mode>; the file's text is read from standard input
  mkdir -p "$(dirname "$1")"
  cat >"$1"
  chmod "$2" "$1"
}

# more <path>: appends standard input to a file put() made. NOTE: keep every
# here-document in this file under 500 bytes. With the bash 5.2.37 on the
# reference machine a here-document of 512 bytes or more never finishes
# (it hangs), so a longer stub is written in several pieces.
more() {
  cat >>"$1"
}

free_port() {
  node -e 'const s = require("net").createServer().listen(0, "127.0.0.1", () => { console.log(s.address().port); s.close(); });'
}

# ---------------------------------------------------------------------------
# The stub tools and the command list shared by every case
# ---------------------------------------------------------------------------

make_stub_tools() {
  put "$sandbox/bin/rustc" 755 <<'EOF'
#!/bin/sh
echo "rustc 9.9.9 (stub)"
EOF
  put "$sandbox/bin/cargo" 755 <<'EOF'
#!/bin/sh
case "$*" in
  *llvm-cov*) echo "cargo-llvm-cov 9.9.2" ;;
  *) echo "cargo 9.9.9 (stub)" ;;
esac
EOF
  put "$sandbox/bin/rustup" 755 <<'EOF'
#!/bin/sh
echo "rustup 9.9.9 (stub)"
EOF
  put "$sandbox/bin/trunk" 755 <<'EOF'
#!/bin/sh
case "$1" in
  build) echo "stub trunk build"; echo "  Downloaded hookcrate v1.0.0 (from the hook)" >&2 ;;
  serve) exec node scripts/serve-stub.mjs ;;
  *) echo "trunk 9.9.4" ;;
esac
EOF
  put "$sandbox/bin/wasm-bindgen" 755 <<'EOF'
#!/bin/sh
echo "wasm-bindgen 9.9.3"
EOF
  put "$sandbox/bin/stub-chrome" 755 <<'EOF'
#!/bin/sh
echo "Stub Chrome 9.9.9"
EOF
  put "$sandbox/commands.txt" 644 <<'EOF'
setup bash scripts/setup-stub.sh
build bash scripts/build-stub.sh
cli-run bash scripts/cli-stub.sh
viewer-build bash scripts/viewer-build-stub.sh
serve node scripts/serve-stub.mjs
EOF
  # The shape of the real list: Trunk commands with --offline, and a quiet cli-run.
  put "$sandbox/commands-trunk.txt" 644 <<'EOF'
setup bash scripts/setup-stub.sh
build bash scripts/build-stub.sh
cli-run bash scripts/cli-stub.sh -q
viewer-build trunk build --release --offline --locked
serve trunk serve --offline
EOF
}

# ---------------------------------------------------------------------------
# The scratch repository
# ---------------------------------------------------------------------------

block() { # <step name> <command line>: one marked block
  printf '<!-- delivery-step: %s -->\n```bash\n%s\n```\n\n' "$1" "$2"
}

# write_readme <repo> <variant>: good | changed-build | extra-block |
# duplicate-build | two-lines | missing-serve | trunk-shape (the shape of the real list)
write_readme() {
  local dir=$1 variant=$2
  {
    printf '# Scratch delivery README\n\nProse before the path.\n\n'
    printf '```bash\necho "an unmarked block is not a delivery command"\n```\n\n'
    block setup 'bash scripts/setup-stub.sh'
    case "$variant" in
      changed-build) block build 'bash scripts/build-stub.sh --changed' ;;
      two-lines) printf '<!-- delivery-step: build -->\n```bash\nbash scripts/build-stub.sh\necho a second command\n```\n\n' ;;
      *) block build 'bash scripts/build-stub.sh' ;;
    esac
    if [ "$variant" = trunk-shape ]; then
      block cli-run 'bash scripts/cli-stub.sh -q'
      block viewer-build 'trunk build --release --offline --locked'
    else
      block cli-run 'bash scripts/cli-stub.sh'
      block viewer-build 'bash scripts/viewer-build-stub.sh'
    fi
    if [ "$variant" = trunk-shape ]; then block serve 'trunk serve --offline'; fi
    if [ "$variant" != missing-serve ] && [ "$variant" != trunk-shape ]; then block serve 'node scripts/serve-stub.mjs'; fi
    if [ "$variant" = extra-block ]; then block lint 'echo lint'; fi
    if [ "$variant" = duplicate-build ]; then block build 'bash scripts/build-stub.sh'; fi
    printf 'Prose after the path.\n'
  } >"$dir/README.md"
}

make_repo() { # <dir> <port> <readme variant>
  local dir=$1 port=$2 variant=$3
  mkdir -p "$dir"
  git init -q -b main "$dir"
  put "$dir/.gitignore" 644 <<'EOF'
target/
EOF
  write_readme "$dir" "$variant"
  put "$dir/Trunk.toml" 644 <<EOF
[serve]
addresses = ["127.0.0.1"]
port = $port

[[hooks]]
stage = "pre_build"
command = "bash"
command_arguments = ["scripts/build-bridge-module.sh"]
EOF
  # The pre-build hook of the real Trunk.toml runs cargo without --offline.
  put "$dir/scripts/build-bridge-module.sh" 755 <<'EOF'
#!/usr/bin/env bash
cargo build -p stub-bridge --release --locked
EOF
  put "$dir/scripts/tool-versions.env" 644 <<'EOF'
RUST_TOOLCHAIN=9.9.9
RUST_COMPONENTS="rustfmt clippy llvm-tools-preview"
RUST_WASM_TARGET=wasm32-unknown-unknown
CARGO_LLVM_COV_VERSION=9.9.2
WASM_BINDGEN_VERSION=9.9.3
TRUNK_VERSION=9.9.4
NODE_MIN_MAJOR=20
EOF
  put "$dir/scripts/setup-stub.sh" 755 <<'EOF'
#!/usr/bin/env bash
echo "stub setup: the pinned tools are already installed"
if [ -n "${STUB_MARK_DIR-}" ]; then : >"$STUB_MARK_DIR/setup-ran"; fi
exit "${STUB_SETUP_EXIT:-0}"
EOF
  put "$dir/scripts/build-stub.sh" 755 <<'EOF'
#!/usr/bin/env bash
echo "stub build"
if [ -n "${STUB_MARK_DIR-}" ]; then : >"$STUB_MARK_DIR/build-ran"; fi
if [ -n "${STUB_BUILD_DOWNLOAD-}" ]; then echo "  Downloaded stubcrate v1.0.0 (registry stub)"; fi
if [ -n "${STUB_BUILD_SLEEP-}" ]; then sleep "$STUB_BUILD_SLEEP"; fi
exit "${STUB_BUILD_EXIT:-0}"
EOF
  put "$dir/scripts/cli-good.json" 644 <<'EOF'
{"kind":"grid-result","version":"0.1","range":{"startBar":1,"barCount":1,"firstFrame":"0","endFrameExclusive":"96000","frameCount":"96000"},"positions":[{"time":{"frame":"0"},"divisions":[5,6]},{"time":{"frame":"4000"},"divisions":[6]},{"time":{"frame":"4800"},"divisions":[5]}]}
EOF
  put "$dir/scripts/cli-stub.sh" 755 <<'EOF'
#!/usr/bin/env bash
good="$(cat "$(dirname "$0")/cli-good.json")"
case "${STUB_CLI_MODE:-good}" in
  good) printf '%s\n' "$good" ;;
  wrong-tick) printf '%s\n' "${good/4800/4801}" ;;
  noisy) printf '%s\n' "$good"; echo "a stray diagnostic" >&2 ;;
  two-lines) printf '%s\n%s\n' "$good" "$good" ;;
  *) echo "unknown STUB_CLI_MODE" >&2; exit 9 ;;
esac
EOF
  put "$dir/scripts/viewer-build-stub.sh" 755 <<'EOF'
#!/usr/bin/env bash
echo "stub viewer build"
if [ -n "${STUB_MARK_DIR-}" ]; then : >"$STUB_MARK_DIR/viewer-build-ran"; fi
EOF
  # A stand-in for `trunk serve`: it listens on the port Trunk.toml names and,
  # like Trunk, has a child process, so a test can see that the whole process
  # group was stopped and not only its first member.
  put "$dir/scripts/serve-stub.mjs" 644 <<'EOF'
import http from "node:http";
import fs from "node:fs";
import { spawn } from "node:child_process";
const toml = fs.readFileSync("Trunk.toml", "utf8");
const port = Number(/^port\s*=\s*(\d+)/m.exec(toml)[1]);
const child = spawn("sleep", ["300"], { stdio: "ignore" });
EOF
  more "$dir/scripts/serve-stub.mjs" <<'EOF'
const dir = process.env.STUB_PID_DIR;
fs.writeFileSync(`${dir}/server.pid`, String(process.pid));
fs.writeFileSync(`${dir}/child.pid`, String(child.pid));
http.createServer((q, r) => r.end("<title>stub</title>")).listen(port, "127.0.0.1");
EOF
  mkdir -p "$dir/measure"
  # A stand-in for the browser smoke: STUB_SMOKE_MODE chooses its result.
  put "$dir/measure/delivery-smoke.mjs" 644 <<'EOF'
import fs from "node:fs";
const marks = process.env.STUB_MARK_DIR;
const mode = process.env.STUB_SMOKE_MODE ?? "ok";
fs.writeFileSync(`${marks}/smoke-ran`, process.argv.slice(2).join(" "));
if (mode === "hang") {
  fs.writeFileSync(`${marks}/smoke-hanging`, "");
  setTimeout(() => {}, 120000);
}
EOF
  more "$dir/measure/delivery-smoke.mjs" <<'EOF'
if (mode === "fail") {
  console.log("stub smoke: a check failed");
  process.exit(1);
}
if (mode === "not-run") {
  console.log("not run: stub reason (a surface was not observed)");
  process.exit(3);
}
if (mode === "ok") console.log("stub smoke: all checks passed");
EOF
  git -C "$dir" add -A
  git -C "$dir" -c user.name=test -c user.email=test@example.invalid -c commit.gpgsign=false commit -q -m "scratch repository"
}

# ---------------------------------------------------------------------------
# The case framework
# ---------------------------------------------------------------------------

TOTAL=0
PASSED=0
FAILED=0
FAILED_NAMES=""
CASE_NAME=""
CASE_FAILED=0
CASE_DIR=""
RUN_OUTPUT=""
RUN_STATUS=0
RUN_ENV=()
REPO=""
PORT=""
PIDS=""
MARKS=""

begin_case() {
  CASE_NAME=$1
  CASE_FAILED=0
  TOTAL=$((TOTAL + 1))
  CASE_DIR="$sandbox/case-$TOTAL"
  mkdir -p "$CASE_DIR"
  RUN_ENV=()
  PIDS="$CASE_DIR/pids"
  MARKS="$CASE_DIR/marks"
  mkdir -p "$PIDS" "$MARKS"
}

new_repo() { # <readme variant> [folder name]
  PORT="$(free_port)"
  REPO="$CASE_DIR/${2:-repo}"
  make_repo "$REPO" "$PORT" "$1"
}

commit_all() { # <repo>: commits whatever changed in the scratch repository
  git -C "$1" add -A
  git -C "$1" -c user.name=test -c user.email=test@example.invalid -c commit.gpgsign=false commit -q -m "scratch change"
}

run_sut() { # [<repo>] <arguments of the script>; a leading repository path becomes --repo <path>
  if [ "${1-}" = "$REPO" ]; then
    shift
    set -- --repo "$REPO" "$@"
  fi
  RUN_OUTPUT="$(env PATH="$sandbox/bin:$PATH" \
    TT_VERIFY_TEST_COMMANDS_FILE="$sandbox/commands.txt" \
    TT_VERIFY_CHROME="$sandbox/bin/stub-chrome" \
    TT_VERIFY_MIN_FREE_GB=1 \
    STUB_PID_DIR="$PIDS" STUB_MARK_DIR="$MARKS" \
    ${RUN_ENV[@]+"${RUN_ENV[@]}"} \
    bash "$sut" "$@" 2>&1)"
  RUN_STATUS=$?
}

expect() { # <what was expected> <status of the test: 0 = held>
  if [ "$2" -ne 0 ]; then
    CASE_FAILED=1
    printf '      expected: %s\n' "$1"
  fi
}
expect_exit() { [ "$RUN_STATUS" -eq "$1" ]; expect "exit status $1 (got $RUN_STATUS)" $?; }
# NOTE: no here-string of the output here: with the bash 5.2.37 of the reference
# machine a here-string of 512 bytes or more never finishes, so a pipe is used.
expect_has() { printf '%s\n' "$RUN_OUTPUT" | grep -Fq -- "$1"; expect "output contains: $1" $?; }
expect_lacks() { ! printf '%s\n' "$RUN_OUTPUT" | grep -Fq -- "$1"; expect "output does not contain: $1" $?; }
expect_file() { [ -e "$1" ]; expect "$2 (a file that should exist: $1)" $?; }
expect_no_file() { [ ! -e "$1" ]; expect "$2 (a file that should not exist: $1)" $?; }
expect_equal() { # <what> <got> <wanted>
  if [ "$2" = "$3" ]; then expect "$1" 0; else expect "$1 (got '$2', wanted '$3')" 1; fi
}

pid_alive() { [ -f "$1" ] && kill -0 "$(cat "$1")" 2>/dev/null; }
port_free() { ! lsof -nP -iTCP:"$1" -sTCP:LISTEN >/dev/null 2>&1; }

# The server stub and its child must both be gone, and the port free.
expect_server_gone() {
  expect_file "$PIDS/server.pid" "the server stub was started"
  if pid_alive "$PIDS/server.pid"; then expect "the server process is gone" 1; fi
  if pid_alive "$PIDS/child.pid"; then expect "the server's child process is gone (the whole group was stopped)" 1; fi
  port_free "$PORT"
  expect "port $PORT is free again" $?
}

# Whatever a case left running is stopped here so a failed case cannot leak.
reap_stubs() {
  local file pid
  for file in "$PIDS"/*.pid; do
    [ -f "$file" ] || continue
    pid="$(cat "$file")"
    kill "$pid" 2>/dev/null
  done
}

end_case() {
  reap_stubs
  if [ "$CASE_FAILED" -eq 0 ]; then
    PASSED=$((PASSED + 1))
    printf 'ok %d - %s\n' "$TOTAL" "$CASE_NAME"
  else
    FAILED=$((FAILED + 1))
    FAILED_NAMES="$FAILED_NAMES
  $TOTAL $CASE_NAME"
    printf 'not ok %d - %s\n' "$TOTAL" "$CASE_NAME"
    printf '      --- output of the script (first 30 lines) ---\n'
    printf '%s\n' "$RUN_OUTPUT" | head -n 30 | sed 's/^/      | /'
  fi
}

kept_clone() { # the path the script printed for a kept clone
  printf '%s\n' "$RUN_OUTPUT" | sed -n 's/^Clone kept for inspection: //p' | head -n 1
}

# ---------------------------------------------------------------------------
# The cases
# ---------------------------------------------------------------------------

case_all_steps_pass() {
  begin_case "every step passes: exit 0, result passed, a report is written, a test command list is never a Full run"
  new_repo good
  run_sut "$REPO"
  expect_exit 0
  expect_has "Result: passed"
  expect_lacks "passed with omitted step"
  expect_has "Full run: no (test command list in use"
  expect_has "Working tree before the run: clean"
  expect_has "==> Step 10 cleanup"
  expect_has "downloads setup: allowed: yes; occurred: none"
  expect_file "$MARKS/smoke-ran" "the stub smoke ran"
  local reports
  reports="$(find "$REPO/target/verify-clean-checkout" -maxdepth 1 -name '*.txt' 2>/dev/null | grep -c .)"
  expect_equal "one report file under target/verify-clean-checkout/" "$reports" 1
  end_case
}

case_changed_readme_command() {
  begin_case "a changed README command fails at step 3 and names the step"
  new_repo changed-build
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 3 readme-parity"
  expect_has "'build'"
  expect_has "differs"
  expect_lacks "==> Step 4 setup"
  expect_no_file "$MARKS/build-ran" "nothing after step 3 ran"
  end_case
}

case_block_not_in_list() {
  begin_case "a marked block that is not in the script's list fails at step 3"
  new_repo extra-block
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 3 readme-parity"
  expect_has "'lint'"
  expect_has "not in the script's command list"
  end_case
}

case_list_command_missing_from_readme() {
  begin_case "a command in the list with no marked block in the README fails at step 3 (both directions)"
  new_repo missing-serve
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 3 readme-parity"
  expect_has "'serve'"
  expect_has "no marked block"
  end_case
}

case_block_name_used_twice() {
  begin_case "a block name used twice fails at step 3"
  new_repo duplicate-build
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 3 readme-parity"
  expect_has "'build'"
  expect_has "used twice"
  end_case
}

case_two_commands_in_a_block() {
  begin_case "a block with two command lines fails at step 3"
  new_repo two-lines
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 3 readme-parity"
  expect_has "'build'"
  expect_has "exactly one"
  end_case
}

case_parity_is_judged_on_the_commit() {
  begin_case "README parity is judged on the commit, not on the working tree"
  # A good commit with a broken uncommitted README still passes ...
  new_repo good first
  write_readme "$REPO" changed-build
  run_sut "$REPO" HEAD
  expect_exit 0
  expect_has "Result: passed"
  # ... and a bad commit with a repaired uncommitted README still fails.
  new_repo changed-build second
  write_readme "$REPO" good
  run_sut "$REPO" HEAD
  expect_exit 1
  expect_has "FAILED at step 3 readme-parity"
  end_case
}

case_skip_setup() {
  begin_case "--skip-setup ends with 'passed with omitted step: setup' and exit 0"
  new_repo good
  run_sut "$REPO" --skip-setup
  expect_exit 0
  expect_has "Result: passed with omitted step: setup"
  expect_has "Setup: skipped (--skip-setup)"
  expect_has "Full run: no (omitted: setup"
  expect_no_file "$MARKS/setup-ran" "setup did not run"
  expect_file "$MARKS/build-ran" "the steps after it ran"
  end_case
}

case_skip_browser() {
  begin_case "--skip-browser ends with 'passed with omitted step: browser-smoke' and exit 0"
  new_repo good
  run_sut "$REPO" --skip-browser
  expect_exit 0
  expect_has "Result: passed with omitted step: browser-smoke"
  expect_has "Full run: no (omitted: browser-smoke"
  expect_no_file "$MARKS/smoke-ran" "the smoke did not run"
  expect_file "$MARKS/setup-ran" "setup ran"
  expect_server_gone
  end_case
}

case_skip_both() {
  begin_case "both omit options list both omitted steps"
  new_repo good
  run_sut "$REPO" --skip-setup --skip-browser
  expect_exit 0
  expect_has "Result: passed with omitted step: setup, browser-smoke"
  expect_has "Steps that ran and passed:"
  end_case
}

case_missing_chrome_is_not_run() {
  begin_case "a missing Chrome is 'not run': exit 3, NOT A PASS, never a plain pass"
  new_repo good
  RUN_ENV=(TT_VERIFY_CHROME=/nonexistent/chrome)
  run_sut "$REPO"
  expect_exit 3
  expect_has "NOT A PASS: step browser-smoke not run: no Chrome found at /nonexistent/chrome"
  expect_has "Full run: no (not run: browser-smoke"
  expect_lacks "Result: passed"
  expect_no_file "$MARKS/smoke-ran" "the smoke did not run"
  expect_file "$MARKS/build-ran" "the steps before it ran"
  expect_server_gone
  end_case
}

case_smoke_not_run_is_not_a_pass() {
  begin_case "a smoke that reports 'not run' (a surface it could not observe) is exit 3, not a pass"
  new_repo good
  RUN_ENV=(STUB_SMOKE_MODE=not-run)
  run_sut "$REPO"
  expect_exit 3
  expect_has "NOT A PASS: step browser-smoke not run: stub reason"
  expect_lacks "Result: passed"
  expect_server_gone
  end_case
}

case_failed_smoke() {
  begin_case "a failed smoke is FAILED at step 9 (exit 1) and the server is still stopped"
  new_repo good
  RUN_ENV=(STUB_SMOKE_MODE=fail)
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 9 browser-smoke"
  expect_server_gone
  expect_has "Clone kept for inspection:"
  end_case
}

case_occupied_port() {
  begin_case "an occupied port fails at step 8 before anything starts, and the other process is left alone"
  new_repo good
  node -e 'require("net").createServer().listen(Number(process.argv[1]), "127.0.0.1")' "$PORT" &
  local occupant=$!
  for _ in $(seq 1 20); do
    port_free "$PORT" || break
    sleep 0.25
  done
  run_sut "$REPO"
  if kill -0 "$occupant" 2>/dev/null; then :; else expect "the process that held the port is still running" 1; fi
  expect_exit 1
  expect_has "FAILED at step 8 serve"
  expect_has "port $PORT is already in use"
  expect_no_file "$PIDS/server.pid" "the server was never started"
  expect_no_file "$MARKS/smoke-ran" "the smoke never ran"
  kill "$occupant" 2>/dev/null
  wait "$occupant" 2>/dev/null
  end_case
}

case_server_group_gone() {
  begin_case "the server's process group is gone after a run (its child too) and the port is free"
  new_repo good
  run_sut "$REPO"
  expect_exit 0
  expect_has "server process group"
  expect_server_gone
  end_case
}

case_interrupt_stops_the_server() {
  begin_case "an interrupted run (SIGTERM) stops the server it started"
  new_repo good
  env PATH="$sandbox/bin:$PATH" TT_VERIFY_TEST_COMMANDS_FILE="$sandbox/commands.txt" \
    TT_VERIFY_CHROME="$sandbox/bin/stub-chrome" TT_VERIFY_MIN_FREE_GB=1 \
    STUB_PID_DIR="$PIDS" STUB_MARK_DIR="$MARKS" STUB_SMOKE_MODE=hang \
    bash "$sut" --repo "$REPO" >"$CASE_DIR/interrupted-output.txt" 2>&1 &
  local runner=$!
  for _ in $(seq 1 200); do
    [ -f "$MARKS/smoke-hanging" ] && break
    sleep 0.25
  done
  expect_file "$MARKS/smoke-hanging" "the run reached the smoke"
  kill -TERM "$runner" 2>/dev/null
  wait "$runner" 2>/dev/null
  RUN_STATUS=$?
  RUN_OUTPUT="$(cat "$CASE_DIR/interrupted-output.txt")"
  [ "$RUN_STATUS" -ne 0 ]
  expect "a non-zero exit status after the interrupt (got $RUN_STATUS)" $?
  expect_server_gone
  end_case
}

case_working_tree_unchanged() {
  begin_case "the working tree is unchanged: no tracked file edited, nothing added outside target/"
  new_repo good
  printf 'a note the person has not committed\n' >"$REPO/notes.txt"
  printf '# edited by the person, not committed\n' >>"$REPO/scripts/setup-stub.sh"
  local before after sum_before sum_after
  before="$(git -C "$REPO" status --short)"
  sum_before="$(shasum -a 256 "$REPO/scripts/setup-stub.sh" "$REPO/README.md" "$REPO/notes.txt")"
  run_sut "$REPO"
  after="$(git -C "$REPO" status --short)"
  sum_after="$(shasum -a 256 "$REPO/scripts/setup-stub.sh" "$REPO/README.md" "$REPO/notes.txt")"
  expect_exit 0
  [ "$before" = "$after" ]
  expect "git status --short is the same before and after (before: $before; after: $after)" $?
  [ "$sum_before" = "$sum_after" ]
  expect "the files the person touched are byte-for-byte the same" $?
  expect_has "Working tree: unchanged"
  expect_has "Working tree before the run: has uncommitted changes (listed in step 1"
  end_case
}

case_unknown_option() {
  begin_case "an unknown option is a usage error: exit 2 with a message and the usage"
  new_repo good
  run_sut "$REPO" --no-such-option
  expect_exit 2
  expect_has "unknown option: --no-such-option"
  expect_has "usage:"
  run_sut --repo
  expect_exit 2
  expect_has "--repo needs a path"
  run_sut "$REPO" no-such-commit-anywhere
  expect_exit 2
  expect_has "not a commit"
  end_case
}

case_distinct_report_names() {
  begin_case "two runs write reports with different names (a later run never overwrites an earlier one)"
  new_repo good
  run_sut "$REPO" --skip-setup --skip-browser
  expect_exit 0
  run_sut "$REPO" --skip-setup --skip-browser
  expect_exit 0
  local names count distinct
  names="$(find "$REPO/target/verify-clean-checkout" -maxdepth 1 -name '*.txt' | sort)"
  count="$(printf '%s\n' "$names" | grep -c .)"
  distinct="$(printf '%s\n' "$names" | sort -u | grep -c .)"
  expect_equal "two report files exist" "$count" 2
  expect_equal "the two report names differ (distinct names)" "$distinct" 2
  end_case
}

case_downloads_allowed_and_occurred() {
  begin_case "downloads allowed and downloads that occurred are recorded apart, per step"
  new_repo good
  RUN_ENV=(STUB_BUILD_DOWNLOAD=1)
  run_sut "$REPO" --skip-browser
  expect_exit 0
  expect_has "downloads setup: allowed: yes; occurred: none"
  expect_has "downloads build: allowed: yes; occurred: "
  expect_has "stubcrate"
  expect_has "downloads cli-run: allowed: yes; occurred: none"
  expect_has "downloads viewer-build: allowed: yes; occurred: none"
  expect_has "downloads serve: allowed: yes; occurred: none"
  end_case
}

case_trunk_offline_is_not_no_downloads() {
  begin_case "with the real list's shape, viewer-build and serve are 'allowed' (the Trunk hook runs cargo without --offline) and cli-run -q is 'not observable'"
  local hook="--offline stops only Trunk's own Cargo call; the pre-build hook scripts/build-bridge-module.sh runs cargo without --offline"
  new_repo trunk-shape
  RUN_ENV=(TT_VERIFY_TEST_COMMANDS_FILE="$sandbox/commands-trunk.txt")
  run_sut "$REPO" --skip-browser
  expect_exit 0
  expect_has "downloads viewer-build: allowed: yes ($hook); occurred: Downloaded hookcrate"
  expect_has "downloads serve: allowed: yes ($hook); occurred: none"
  expect_has "downloads cli-run: allowed: yes; occurred: not observable (cargo run -q prints no download lines)"
  expect_lacks "allowed: no (--offline)"
  # The same commands with a Trunk.toml that has no hook: --offline is then all there is.
  new_repo trunk-shape nohook
  printf '[serve]\naddresses = ["127.0.0.1"]\nport = %s\n' "$PORT" >"$REPO/Trunk.toml"
  commit_all "$REPO"
  run_sut "$REPO" --skip-browser
  expect_exit 0
  expect_has "downloads viewer-build: allowed: no (--offline); occurred: "
  expect_has "downloads serve: allowed: no (--offline); occurred: none"
  end_case
}

case_checksum_mismatch_is_not_a_full_run() {
  begin_case "a script or smoke file that differs from the clone's copy gives 'Full run: no' with the reason"
  # The smoke file edited in the working tree and not committed.
  new_repo good smoke
  printf '// edited in the working tree, not committed\n' >>"$REPO/measure/delivery-smoke.mjs"
  run_sut "$REPO"
  expect_exit 0
  expect_has "Full run: no ("
  expect_has "the smoke file differs from the clone's copy"
  expect_has "measure/delivery-smoke.mjs ("
  # A different script committed in the clone: only the script differs.
  new_repo good script
  printf '#!/bin/sh\n' >"$REPO/scripts/verify-clean-checkout.sh"
  commit_all "$REPO"
  run_sut "$REPO"
  expect_exit 0
  expect_has "this script differs from the clone's copy"
  expect_lacks "the smoke file differs from the clone's copy"
  # Control: an identical copy of the script committed, the smoke file untouched: neither reason.
  new_repo good same
  cp "$sut" "$REPO/scripts/verify-clean-checkout.sh"
  commit_all "$REPO"
  run_sut "$REPO"
  expect_exit 0
  expect_lacks "differs from the clone's copy"
  expect_equal "both checksums equal the clone's copies" "$(printf '%s\n' "$RUN_OUTPUT" | grep -c "equals the clone's copy.*: yes$")" 2
  end_case
}

case_seam_is_refused_on_the_scripts_own_repository() {
  begin_case "the test seam is a usage error (exit 2) when --repo is the script's own repository, or when --repo is not given"
  new_repo good
  run_sut --repo "$root"
  expect_exit 2
  expect_has "TT_VERIFY_TEST_COMMANDS_FILE is a test seam"
  run_sut
  expect_exit 2
  expect_has "TT_VERIFY_TEST_COMMANDS_FILE is a test seam"
  end_case
}

case_cli_run_is_checked() {
  begin_case "the command line run is checked: a wrong tick, a stray line on standard error, two lines"
  new_repo good
  RUN_ENV=(STUB_CLI_MODE=wrong-tick)
  run_sut "$REPO" --skip-browser
  expect_exit 1
  expect_has "FAILED at step 6 cli-run"
  expect_has "4800"
  RUN_ENV=(STUB_CLI_MODE=noisy)
  run_sut "$REPO" --skip-browser
  expect_exit 1
  expect_has "FAILED at step 6 cli-run"
  expect_has "standard error"
  RUN_ENV=(STUB_CLI_MODE=two-lines)
  run_sut "$REPO" --skip-browser
  expect_exit 1
  expect_has "FAILED at step 6 cli-run"
  expect_has "exactly one"
  end_case
}

case_failed_step_keeps_the_clone() {
  begin_case "a failed step stops the run, names the step, and keeps the clone"
  new_repo good
  RUN_ENV=(STUB_BUILD_EXIT=7)
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 5 build"
  expect_has "exit status 7"
  expect_lacks "==> Step 6 cli-run"
  expect_has "==> Step 10 cleanup"
  local clone
  clone="$(kept_clone)"
  local kept=no
  if [ -n "$clone" ] && [ -d "$clone" ]; then kept=yes; fi
  expect_equal "the clone path is printed and the folder exists (path: '$clone')" "$kept" yes
  # The advice to remove a kept clone is shell-safe: a path with a space is quoted, in both places.
  new_repo good "repo with space"
  RUN_ENV=(STUB_BUILD_EXIT=7)
  run_sut "$REPO"
  expect_exit 1
  expect_has 'rm -r '"$(printf '%q' "$REPO")"'/target/verify-clean-checkout/'
  run_sut "$REPO"
  expect_has "kept clone from an earlier run:"
  expect_has "(remove by hand: rm -r $(printf '%q' "$REPO")/target/verify-clean-checkout/"
  expect_lacks "rm -r $REPO"
  end_case
}

case_hang_guard() {
  begin_case "a hang guard stops a stuck step: FAILED, the guard named"
  new_repo good
  RUN_ENV=(TT_VERIFY_BUILD_TIMEOUT=2 STUB_BUILD_SLEEP=60)
  local started=$SECONDS
  run_sut "$REPO" --skip-browser
  expect_exit 1
  expect_has "FAILED at step 5 build"
  expect_has "hang guard"
  [ $((SECONDS - started)) -lt 45 ]
  expect "the run ended long before the stuck command would have" $?
  end_case
}

case_cargo_environment() {
  begin_case "a Cargo environment variable that applies fails step 1"
  new_repo good
  RUN_ENV=(RUSTFLAGS=-Dwarnings)
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 1 environment"
  expect_has "RUSTFLAGS"
  expect_lacks "==> Step 2 clone"
  end_case
}

case_free_disk_minimum() {
  begin_case "too little free disk fails step 1 before anything is cloned"
  new_repo good
  RUN_ENV=(TT_VERIFY_MIN_FREE_GB=100000000)
  run_sut "$REPO"
  expect_exit 1
  expect_has "FAILED at step 1 environment"
  expect_has "free disk"
  end_case
}

# ---------------------------------------------------------------------------
# Run
# ---------------------------------------------------------------------------

if [ ! -f "$sut" ]; then
  echo "test-verify-clean-checkout: $sut does not exist" >&2
  exit 1
fi
command -v node >/dev/null 2>&1 || { echo "test-verify-clean-checkout: node is needed" >&2; exit 1; }
command -v lsof >/dev/null 2>&1 || { echo "test-verify-clean-checkout: lsof is needed" >&2; exit 1; }

mkdir -p "$sandbox"
make_stub_tools
echo "==> Tests of scripts/verify-clean-checkout.sh (scratch folder: $sandbox)"

# TT_TEST_ONLY="case_skip_setup case_hang_guard" runs just those cases.
run_case() {
  if [ -z "${TT_TEST_ONLY-}" ]; then "$1"; return; fi
  case " $TT_TEST_ONLY " in *" $1 "*) "$1" ;; esac
}

run_case case_all_steps_pass
run_case case_changed_readme_command
run_case case_block_not_in_list
run_case case_list_command_missing_from_readme
run_case case_block_name_used_twice
run_case case_two_commands_in_a_block
run_case case_parity_is_judged_on_the_commit
run_case case_skip_setup
run_case case_skip_browser
run_case case_skip_both
run_case case_missing_chrome_is_not_run
run_case case_smoke_not_run_is_not_a_pass
run_case case_failed_smoke
run_case case_occupied_port
run_case case_server_group_gone
run_case case_interrupt_stops_the_server
run_case case_working_tree_unchanged
run_case case_unknown_option
run_case case_distinct_report_names
run_case case_downloads_allowed_and_occurred
run_case case_trunk_offline_is_not_no_downloads
run_case case_checksum_mismatch_is_not_a_full_run
run_case case_seam_is_refused_on_the_scripts_own_repository
run_case case_cli_run_is_checked
run_case case_failed_step_keeps_the_clone
run_case case_hang_guard
run_case case_cargo_environment
run_case case_free_disk_minimum

echo ""
echo "==> $TOTAL cases: $PASSED passed, $FAILED failed"
if [ "$FAILED" -ne 0 ]; then
  printf 'Failed cases:%s\n' "$FAILED_NAMES"
fi
if [ -z "${TT_KEEP_TESTS-}" ]; then
  case "$sandbox" in
    "$root"/target/verify-tests/run-*) rm -rf "$sandbox" ;;
  esac
else
  echo "Scratch folder kept: $sandbox"
fi
[ "$FAILED" -eq 0 ]
