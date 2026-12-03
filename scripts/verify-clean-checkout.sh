#!/usr/bin/env bash
# The delivery check of TimeTravel (Bolt 7, unit U8; AC6.1.5, NFR7, NFR9, NFR10).
#
#   scripts/verify-clean-checkout.sh [--skip-setup] [--skip-browser] [--repo <path>] [<commit>]
#
# It proves that a fresh clone of one exact commit can be set up, built, run and
# served as the README says. The commit defaults to HEAD, --repo to the repository
# this script is in. Ten steps, each timed (recorded, never gated):
#
#   1 environment    versions, Cargo configuration, free disk, system tools
#   2 clone          the exact commit, into target/verify-clean-checkout/<commit>-<UTC>/work
#   3 readme-parity  the script's command list against the CLONE's README, both ways
#   4 setup          the documented setup command (needs the network)
#   5 build          the documented build command
#   6 cli-run        the AC6.1.1 request: exit 0, empty stderr, one line, frames, ticks
#   7 viewer-build   the documented release build of the viewer
#   8 serve          the documented serve command, on the port Trunk.toml names
#   9 browser-smoke  measure/delivery-smoke.mjs from the clone, in headless Chrome
#  10 cleanup        stops only what this run started, removes the clone, checks the tree
#
# How it ends (the last lines it prints are "Full run: ...", "Result: ..." and
# "Report: ..."):
#   exit 0  "Result: passed", or "Result: passed with omitted step: <names>"
#           (--skip-setup omits setup, --skip-browser omits browser-smoke)
#   exit 1  "Result: FAILED at step <n> <name>" (the first failed step; the run
#           stops there, still cleans up, and keeps its clone and prints where it is)
#   exit 2  a usage error (unknown option, a missing value, a commit that does not exist)
#   exit 3  "Result: NOT A PASS: step <name> not run: <reason>" (a step could not
#           run, for example no Chrome; never a pass)
# Precedence: a failed step, then not run, then omitted. "Full run: yes" only when
# no step was omitted or not run. The evidence of AC6.1.5 (the candidate commit and
# the merged main commit) must show "Full run: yes", from a clean working tree at
# the commit verified, so that this script and the smoke file are identical to the
# clone's copies (the checksums are printed).
#
# The commands. The five delivery commands are listed in real_command_list below
# (the ONE list). Each must appear, as a whole line and word for word, as the only
# line of exactly one marked block of the clone's README (a line
# "<!-- delivery-step: <name> -->" immediately before a fenced bash block), and
# every marked block must be in the list; a block name used twice fails. The script
# never runs text read from the README.
#
# Files. The script writes only under <repo>/target/verify-clean-checkout/ : the
# clone, the logs of each step and the plain-text report, all named
# <commit>-<UTC timestamp>, so a later run never overwrites an earlier one. It
# edits no tracked file and installs nothing but what the setup command installs.
# A successful run removes its clone; a run with a failed step keeps it. Kept
# clones are removed by hand (rm -r <path>).
#
# Processes. Every command runs in its own process group (a subshell with job
# control), so a hang guard or an interrupt stops exactly what this run started and
# nothing else (no kill by name). The server is checked before it starts (nothing may
# listen on its port, on any address), the listener that answers must belong to the
# recorded group, and only that group is stopped. A trap on exit, interrupt and
# termination runs the same clean-up.
#
# Settings (environment variables; defaults in brackets):
#   TT_VERIFY_SETUP_TIMEOUT, TT_VERIFY_BUILD_TIMEOUT, TT_VERIFY_CLI_RUN_TIMEOUT,
#   TT_VERIFY_VIEWER_BUILD_TIMEOUT, TT_VERIFY_SERVE_TIMEOUT, TT_VERIFY_SMOKE_TIMEOUT
#       hang guards in seconds [900 each]; they stop a stuck step and are not
#       performance targets
#   TT_VERIFY_MIN_FREE_GB   the free-disk minimum of step 1 [15]
#   TT_VERIFY_CHROME        the Chrome executable for the smoke
#                           [/Applications/Google Chrome.app/Contents/MacOS/Google Chrome]
#
# THE TEST SEAM. scripts/test-verify-clean-checkout.sh builds scratch repositories
# with stub commands and runs this script on them. For that, and only that, the
# variable TT_VERIFY_TEST_COMMANDS_FILE may name a file of "<step name> <command>"
# lines that replaces the built-in list. The script refuses it (a usage error) unless
# --repo names a repository other than the one this script is in, and a run that
# used it is never "Full run: yes", so it cannot produce AC6.1.5 evidence. A real
# run uses the built-in list.
#
# NOTE for editors: keep every here-document in this file under 500 bytes, and
# use no here-string for data of unknown size (the bash 5.2.37 of the reference
# machine never finishes one of 512 bytes or more); this file uses none of
# either, and walks multi-line text with parameter expansion instead.
set -u

script_path="$(cd "$(dirname "$0")" && pwd -P)/$(basename "$0")"
script_repo="$(cd "$(dirname "$script_path")/.." && pwd -P)"

# ---------------------------------------------------------------------------
# The command list (the one place the five delivery commands are written)
# ---------------------------------------------------------------------------

# The AC6.1.1 request on one line; kept in its own function so the list stays short.
cli_run_command() {
  printf '%s' "printf '%s' '{\"version\":\"0.1\",\"tempo\":{\"value\":\"120\",\"note\":\"quarter\"},\"meter\":{\"numerator\":4,\"denominator\":4},\"beatGrouping\":[1,1,1,1],\"sampleRate\":48000,\"startBar\":1,\"barCount\":1,\"divisions\":[5,6]}' | cargo run -q -p timetravel-cli --bin timetravel"
}

real_command_list() {
  printf '%s\n' 'setup scripts/setup-tools.sh'
  printf '%s\n' 'build cargo build --workspace --locked'
  printf 'cli-run %s\n' "$(cli_run_command)"
  printf '%s\n' 'viewer-build trunk build --release --offline --locked'
  printf '%s\n' 'serve trunk serve --offline'
}

# ---------------------------------------------------------------------------
# Usage
# ---------------------------------------------------------------------------

usage() {
  printf '%s\n' \
    'usage: scripts/verify-clean-checkout.sh [--skip-setup] [--skip-browser] [--repo <path>] [<commit>]' \
    '  --skip-setup    leave step 4 (setup) out; the run ends "passed with omitted step: setup"' \
    '  --skip-browser  leave step 9 (browser smoke) out; "passed with omitted step: browser-smoke"' \
    '  --repo <path>   the repository to verify (default: the one this script is in)' \
    '  <commit>        the commit to verify (default: HEAD)' \
    'exit status: 0 passed, 1 failed, 2 usage error, 3 not a pass (a step could not run)'
}

usage_error() {
  printf 'verify-clean-checkout: %s\n' "$1" >&2
  usage >&2
  exit 2
}

# ---------------------------------------------------------------------------
# Options
# ---------------------------------------------------------------------------

skip_setup=no
skip_browser=no
repo_arg=""
commit_arg=""
while [ $# -gt 0 ]; do
  case "$1" in
    --skip-setup) skip_setup=yes ;;
    --skip-browser) skip_browser=yes ;;
    --repo)
      [ $# -ge 2 ] || usage_error "--repo needs a path"
      repo_arg=$2
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    -*) usage_error "unknown option: $1" ;;
    *)
      [ -z "$commit_arg" ] || usage_error "more than one commit given: $commit_arg and $1"
      commit_arg=$1
      ;;
  esac
  shift
done

check_seconds() { # <variable name> <value>
  case "$2" in
    '' | *[!0-9]* | 0) usage_error "$1 must be a whole number, 1 or more (got '$2')" ;;
  esac
}
GUARD_SETUP="${TT_VERIFY_SETUP_TIMEOUT:-900}"
GUARD_BUILD="${TT_VERIFY_BUILD_TIMEOUT:-900}"
GUARD_CLI_RUN="${TT_VERIFY_CLI_RUN_TIMEOUT:-900}"
GUARD_VIEWER_BUILD="${TT_VERIFY_VIEWER_BUILD_TIMEOUT:-900}"
GUARD_SERVE="${TT_VERIFY_SERVE_TIMEOUT:-900}"
GUARD_SMOKE="${TT_VERIFY_SMOKE_TIMEOUT:-900}"
MIN_FREE_GB="${TT_VERIFY_MIN_FREE_GB:-15}"
check_seconds TT_VERIFY_SETUP_TIMEOUT "$GUARD_SETUP"
check_seconds TT_VERIFY_BUILD_TIMEOUT "$GUARD_BUILD"
check_seconds TT_VERIFY_CLI_RUN_TIMEOUT "$GUARD_CLI_RUN"
check_seconds TT_VERIFY_VIEWER_BUILD_TIMEOUT "$GUARD_VIEWER_BUILD"
check_seconds TT_VERIFY_SERVE_TIMEOUT "$GUARD_SERVE"
check_seconds TT_VERIFY_SMOKE_TIMEOUT "$GUARD_SMOKE"
check_seconds TT_VERIFY_MIN_FREE_GB "$MIN_FREE_GB"
CHROME_PATH="${TT_VERIFY_CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"

# ---------------------------------------------------------------------------
# The repository, the commit and the command list
# ---------------------------------------------------------------------------

repo="$(git -C "${repo_arg:-$script_repo}" rev-parse --show-toplevel 2>/dev/null)" ||
  usage_error "${repo_arg:-$script_repo} is not inside a git repository"
repo="$(cd "$repo" && pwd -P)"
commit="${commit_arg:-HEAD}"
sha="$(git -C "$repo" rev-parse --verify --quiet "${commit}^{commit}")" ||
  usage_error "$commit is not a commit in $repo"
short="$(git -C "$repo" rev-parse --short=12 "$sha")"

TEST_LIST=no
if [ -n "${TT_VERIFY_TEST_COMMANDS_FILE-}" ]; then
  [ "$repo" != "$script_repo" ] ||
    usage_error "TT_VERIFY_TEST_COMMANDS_FILE is a test seam: it works only with --repo naming a repository other than this script's own"
  [ -f "$TT_VERIFY_TEST_COMMANDS_FILE" ] || usage_error "TT_VERIFY_TEST_COMMANDS_FILE is not a file: $TT_VERIFY_TEST_COMMANDS_FILE"
  TEST_LIST=yes
  command_text="$(cat "$TT_VERIFY_TEST_COMMANDS_FILE")"
else
  command_text="$(real_command_list)"
fi

LIST_NAMES=()
LIST_CMDS=()
list_rest="$command_text"
while [ -n "$list_rest" ]; do
  list_line="${list_rest%%$'\n'*}"
  if [ "$list_line" = "$list_rest" ]; then list_rest=""; else list_rest="${list_rest#*$'\n'}"; fi
  [ -n "$list_line" ] || continue
  list_name="${list_line%% *}"
  list_cmd="${list_line#* }"
  { [ "$list_name" != "$list_line" ] && [ -n "$list_cmd" ]; } || usage_error "bad line in the command list: $list_line"
  for known in ${LIST_NAMES[@]+"${LIST_NAMES[@]}"}; do
    [ "$known" != "$list_name" ] || usage_error "the command list names '$list_name' twice"
  done
  LIST_NAMES+=("$list_name")
  LIST_CMDS+=("$list_cmd")
done

cmd_of() { # <step name>: the command the list holds for it
  local i=0
  while [ $i -lt ${#LIST_NAMES[@]} ]; do
    if [ "${LIST_NAMES[$i]}" = "$1" ]; then
      printf '%s' "${LIST_CMDS[$i]}"
      return 0
    fi
    i=$((i + 1))
  done
  return 1
}
for required in setup build cli-run viewer-build serve; do
  cmd_of "$required" >/dev/null || usage_error "the command list has no command for '$required'"
done

# ---------------------------------------------------------------------------
# Names, folders and the report
# ---------------------------------------------------------------------------

out_root="$repo/target/verify-clean-checkout"
mkdir -p "$out_root" || usage_error "cannot create $out_root"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
run_id="$short-$stamp"
suffix=1
until mkdir "$out_root/$run_id" 2>/dev/null; do
  suffix=$((suffix + 1))
  run_id="$short-$stamp-$suffix"
done
run_dir="$out_root/$run_id"
work="$run_dir/work"
logs="$run_dir/logs"
mkdir -p "$logs"
REPORT="$out_root/$run_id.txt"
: >"$REPORT"

say() {
  printf '%s\n' "$*"
  printf '%s\n' "$*" >>"$REPORT"
}

say_text() { # <text> <prefix>: the lines of a text, indented
  local rest=$1 line
  while [ -n "$rest" ]; do
    line="${rest%%$'\n'*}"
    if [ "$line" = "$rest" ]; then rest=""; else rest="${rest#*$'\n'}"; fi
    say "$2$line"
  done
}

say_file() { # <file> <prefix>: the lines of a file, indented
  local line
  [ -r "$1" ] || return 0
  while IFS= read -r line || [ -n "$line" ]; do say "$2$line"; done <"$1"
}

format_time() { printf '%dm %02ds' $(($1 / 60)) $(($1 % 60)); }

# ---------------------------------------------------------------------------
# Process groups: start, wait with a hang guard, stop
# ---------------------------------------------------------------------------

own_pgid="$(ps -o pgid= -p $$ 2>/dev/null | tr -d ' ')"
ACTIVE_PGID=""
SERVER_PGID=""
LAUNCH_PID=""
GUARD_STATUS=0
GUARD_FIRED=no

group_alive() { kill -0 -- "-$1" 2>/dev/null; }

# Stops a process group THIS RUN started: TERM, then KILL after ten seconds.
# Returns 0 when the group is gone. Never touches this script's own group.
stop_group() {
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
  stop_group "$SERVER_PGID"
  SERVER_PGID=""
}

# The traps below run this function.
# shellcheck disable=SC2329
interrupted() { # <signal name> <exit status>
  say ""
  say "interrupted by $1: stopping what this run started (the clone, if any, is kept: $work)"
  on_exit
  exit "$2"
}
trap on_exit EXIT
trap 'interrupted TERM 143' TERM
trap 'interrupted INT 130' INT
trap 'interrupted HUP 129' HUP

# Starts <command> in its own process group, in <dir> (default: the clone), with
# its standard output and error in logs/<name>.out and .err and its exit status in
# logs/<name>.status when it ends. Sets LAUNCH_PID (also the group id).
launch_group() { # <name> <command> [dir]
  local name=$1 cmd=$2 dir=${3:-$work}
  local status="$logs/$name.status"
  rm -f "$status" "$status.tmp"
  LAUNCH_PID="$(
    set -m
    cd "$dir" || exit 1
    (
      bash -c "$cmd" >"$logs/$name.out" 2>"$logs/$name.err" </dev/null
      echo $? >"$status.tmp"
      mv "$status.tmp" "$status"
    ) >/dev/null 2>&1 &
    echo $!
  )"
}

# Runs <command> to its end or to the hang guard. Sets GUARD_STATUS and GUARD_FIRED.
run_guarded() { # <name> <seconds> <command>
  local name=$1 limit=$2 cmd=$3 started=$SECONDS
  GUARD_FIRED=no
  GUARD_STATUS=126
  launch_group "$name" "$cmd"
  [ -n "$LAUNCH_PID" ] || return 0
  ACTIVE_PGID=$LAUNCH_PID
  while [ ! -e "$logs/$name.status" ] && group_alive "$ACTIVE_PGID"; do
    if [ $((SECONDS - started)) -ge "$limit" ]; then
      GUARD_FIRED=yes
      stop_group "$ACTIVE_PGID"
      break
    fi
    sleep 0.2
  done
  if [ -e "$logs/$name.status" ]; then GUARD_STATUS="$(cat "$logs/$name.status")"; else GUARD_STATUS=143; fi
  stop_group "$ACTIVE_PGID" # anything the command left behind
  ACTIVE_PGID=""
}

# ---------------------------------------------------------------------------
# Steps: bookkeeping
# ---------------------------------------------------------------------------

STEP_NAME=("" environment clone readme-parity setup build cli-run viewer-build serve browser-smoke cleanup)
RESULT=()
REASON=()
TIMES=()
for n in 1 2 3 4 5 6 7 8 9 10; do
  RESULT[$n]="not reached"
  REASON[$n]=""
  TIMES[$n]=""
done
CUR=0
STEP_START=0

begin_step() {
  CUR=$1
  STEP_START=$SECONDS
  say ""
  say "==> Step $1 ${STEP_NAME[$1]}"
}

# finish_step <passed|failed|"not run"|omitted> [reason]; returns 1 for failed.
finish_step() {
  RESULT[$CUR]=$1
  REASON[$CUR]=${2:-}
  TIMES[$CUR]=$((SECONDS - STEP_START))
  say "    -> $1${2:+: $2} ($(format_time "${TIMES[$CUR]}"))"
  [ "$1" != failed ]
}

show_log_tails() { # <name>
  if [ -s "$logs/$1.err" ]; then
    say "    last lines of standard error ($logs/$1.err):"
    say_text "$(tail -n 15 "$logs/$1.err")" "      "
  fi
  if [ -s "$logs/$1.out" ]; then
    say "    last lines of standard output ($logs/$1.out):"
    say_text "$(tail -n 15 "$logs/$1.out")" "      "
  fi
}

line_count() { wc -l <"$1" 2>/dev/null | tr -d ' '; }

guard_of() { # <step name>
  case "$1" in
    setup) printf '%s' "$GUARD_SETUP" ;;
    build) printf '%s' "$GUARD_BUILD" ;;
    cli-run) printf '%s' "$GUARD_CLI_RUN" ;;
    viewer-build) printf '%s' "$GUARD_VIEWER_BUILD" ;;
    serve) printf '%s' "$GUARD_SERVE" ;;
    *) printf '%s' "$GUARD_SMOKE" ;;
  esac
}

guard_variable() { # <step name>: the environment variable that sets its hang guard
  case "$1" in
    setup) printf TT_VERIFY_SETUP_TIMEOUT ;;
    build) printf TT_VERIFY_BUILD_TIMEOUT ;;
    cli-run) printf TT_VERIFY_CLI_RUN_TIMEOUT ;;
    viewer-build) printf TT_VERIFY_VIEWER_BUILD_TIMEOUT ;;
    serve) printf TT_VERIFY_SERVE_TIMEOUT ;;
    *) printf TT_VERIFY_SMOKE_TIMEOUT ;;
  esac
}

# Runs the step's own command from the list under its hang guard. Returns 0 when
# the command ended with status 0; otherwise reports why, finishes the step as
# failed and returns 1.
run_listed_command() { # <step name>
  local name=$1 cmd limit
  cmd="$(cmd_of "$name")"
  limit="$(guard_of "$name")"
  say "  command: $cmd"
  say "  run in: $work (hang guard $limit s)"
  run_guarded "$name" "$limit" "$cmd"
  say "  logs: $logs/$name.out ($(line_count "$logs/$name.out") lines), $logs/$name.err ($(line_count "$logs/$name.err") lines)"
  if [ "$GUARD_FIRED" = yes ]; then
    show_log_tails "$name"
    finish_step failed "hang guard fired: $name did not finish within $limit s and was stopped (change the limit with $(guard_variable "$name"))"
    return 1
  fi
  if [ "$GUARD_STATUS" -ne 0 ]; then
    show_log_tails "$name"
    finish_step failed "the command failed with exit status $GUARD_STATUS: $cmd"
    return 1
  fi
  return 0
}

# ---------------------------------------------------------------------------
# Step helpers: tools, checksums, downloads
# ---------------------------------------------------------------------------

platform_text() {
  local product version build model chip
  product="$(sw_vers -productName 2>/dev/null || uname -s)"
  version="$(sw_vers -productVersion 2>/dev/null || uname -r)"
  build="$(sw_vers -buildVersion 2>/dev/null)"
  model="$(sysctl -n hw.model 2>/dev/null)"
  chip="$(sysctl -n machdep.cpu.brand_string 2>/dev/null)"
  printf '%s %s (%s); %s, %s, %s' "$product" "$version" "${build:-no build id}" "${model:-unknown model}" "${chip:-unknown chip}" "$(uname -m)"
}

# One line per tool: its version as installed, or why it is not available.
probe_one() { # <dir> <label> <command...>
  local dir=$1 label=$2 text
  shift 2
  if text="$(cd "$dir" && "$@" 2>&1)"; then
    printf '%s: %s\n' "$label" "$(printf '%s\n' "$text" | head -n 1)"
  else
    printf '%s: not available (%s)\n' "$label" "$(printf '%s\n' "$text" | head -n 1)"
  fi
}

probe_tools() { # <dir>
  probe_one "$1" rustc rustc --version
  probe_one "$1" cargo cargo --version
  probe_one "$1" rustup rustup --version
  probe_one "$1" cargo-llvm-cov cargo llvm-cov --version
  probe_one "$1" wasm-bindgen wasm-bindgen --version
  probe_one "$1" trunk trunk --version
  probe_one "$1" node node --version
}

sum_of() { shasum -a 256 "$1" 2>/dev/null | cut -d' ' -f1; }

# The tool versions the clone's scripts/tool-versions.env pins, one "<tool> <version>" per line.
pinned_versions() { # <env file>
  (
    # shellcheck disable=SC1090
    . "$1" || exit 1
    printf 'rustc %s\ncargo-llvm-cov %s\nwasm-bindgen %s\ntrunk %s\n' "${RUST_TOOLCHAIN-}" "${CARGO_LLVM_COV_VERSION-}" "${WASM_BINDGEN_VERSION-}" "${TRUNK_VERSION-}"
  )
}

# Prints the tools whose installed version (in the probe text) is not the pinned one.
version_mismatches() { # <pinned lines> <probe text>
  local rest=$1 entry tool pinned line pattern
  while [ -n "$rest" ]; do
    entry="${rest%%$'\n'*}"
    if [ "$entry" = "$rest" ]; then rest=""; else rest="${rest#*$'\n'}"; fi
    tool="${entry%% *}"
    pinned="${entry#* }"
    { [ "$pinned" != "$entry" ] && [ -n "$pinned" ]; } || continue
    line="$(printf '%s\n' "$2" | grep "^$tool: " | head -n 1)"
    pattern="[ v]$(printf '%s' "$pinned" | sed 's/\./\\./g')([^0-9.]|\$)"
    if ! printf '%s\n' "$line" | grep -Eq "$pattern"; then
      printf '%s pinned %s, installed: %s\n' "$tool" "$pinned" "${line:-no reading}"
    fi
  done
}

DL_SETUP=""
DL_BUILD=""
DL_CLI_RUN=""
DL_VIEWER_BUILD=""
DL_SERVE=""

# What the logs of a step show was downloaded or installed ("none" when the logs
# show nothing). Covered: everything the step's command wrote to its standard
# output and error. For setup that is rustup's and cargo install's lines; for
# build the Cargo lines; for viewer-build and serve it is Trunk's output, which
# includes the output of the pre-build hook in Trunk.toml (scripts/build-bridge-module.sh
# runs cargo) as far as Trunk forwards it. A quiet command (cargo run -q, or any
# command with -q or --quiet) prints no download lines, so when it shows nothing
# the answer is "not observable", never "none".
downloads_in_logs() { # <step name>
  local found cmd
  found="$(cat "$logs/$1.out" "$logs/$1.err" 2>/dev/null |
    grep -E -i '(^|[[:space:]])(downloading|downloaded)([[:space:]]|$)|^info: (downloading|installing)|installed package|^[[:space:]]*updating (crates\.io|git)' |
    sed 's/^[[:space:]]*//' | head -n 8 | awk 'BEGIN { ORS = "; " } { print }' | sed 's/; $//')"
  if [ -z "$found" ]; then
    cmd="$(cmd_of "$1")"
    case " $cmd " in
      *" -q "* | *" --quiet "*) found="not observable (cargo run -q prints no download lines)" ;;
    esac
  fi
  printf '%s' "${found:-none}"
}

set_downloads() { # <step name> <text>
  case "$1" in
    setup) DL_SETUP=$2 ;;
    build) DL_BUILD=$2 ;;
    cli-run) DL_CLI_RUN=$2 ;;
    viewer-build) DL_VIEWER_BUILD=$2 ;;
    serve) DL_SERVE=$2 ;;
  esac
}

get_downloads() { # <step name>
  case "$1" in
    setup) printf '%s' "$DL_SETUP" ;;
    build) printf '%s' "$DL_BUILD" ;;
    cli-run) printf '%s' "$DL_CLI_RUN" ;;
    viewer-build) printf '%s' "$DL_VIEWER_BUILD" ;;
    serve) printf '%s' "$DL_SERVE" ;;
  esac
}

# The scripts that the clone's Trunk.toml runs as hooks (command_arguments) and
# that call cargo without --offline. Trunk's --offline applies only to Trunk's
# own Cargo call; a hook is its own command. Read once, in step 2, because the
# clone is gone by the time the summary is printed.
HOOK_CARGO_SCRIPTS=""

find_online_hook_cargo() { # prints the hook script names (relative to the clone), space separated
  local toml="$work/Trunk.toml" args arg found=""
  [ -f "$toml" ] || return 0
  args="$(sed -n 's/^[[:space:]]*command_arguments[[:space:]]*=[[:space:]]*\[\(.*\)\].*/\1/p' "$toml" | tr ',' '\n' | sed 's/^[[:space:]]*"//; s/"[[:space:]]*$//')"
  for arg in $args; do
    [ -f "$work/$arg" ] || continue
    if grep -E '(^|[[:space:]])cargo[[:space:]]' "$work/$arg" | grep -v -e '--offline' | grep -q .; then
      found="$found${found:+ }$arg"
    fi
  done
  printf '%s' "$found"
}

# Whether a step's command was allowed to use the network: yes, no (--skip-setup)
# or no (--offline). A Trunk command with --offline is still "yes" when a hook in
# Trunk.toml runs cargo without --offline.
downloads_allowed() { # <step name>
  local cmd
  if [ "$1" = setup ] && [ "$skip_setup" = yes ]; then
    printf 'no (--skip-setup)'
    return
  fi
  cmd="$(cmd_of "$1")"
  case " $cmd " in
    *" --offline "*)
      case "$cmd" in
        "trunk "*)
          if [ -n "$HOOK_CARGO_SCRIPTS" ]; then
            printf "yes (--offline stops only Trunk's own Cargo call; the pre-build hook %s runs cargo without --offline)" "$HOOK_CARGO_SCRIPTS"
            return
          fi
          ;;
      esac
      printf 'no (--offline)'
      ;;
    *) printf 'yes' ;;
  esac
}

listeners_on() { # <port>: the listening sockets on the port, on any address
  lsof -nP -iTCP:"$1" -sTCP:LISTEN 2>/dev/null
}

listener_pids_on() { # <port>
  lsof -nP -iTCP:"$1" -sTCP:LISTEN -t 2>/dev/null | sort -u
}

# ---------------------------------------------------------------------------
# Step 1: environment
# ---------------------------------------------------------------------------

TOOLS_BEFORE=""
TOOLS_AFTER=""
STATUS_BEFORE=""
STATUS_CAPTURED=no
CARGO_CONFIG_TEXT=""
CHROME_STATE=""
CHROME_VERSION=""
NODE_MAJOR=0

step_1() {
  begin_step 1
  local problems="" tool where dir file found_config env_found avail_kb need_kb
  say "  date (UTC): $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  say "  commit asked for: $commit -> $sha"
  say "  repository: $repo"
  say "  platform: $(platform_text)"
  if [ "$TEST_LIST" = yes ]; then say "  TEST SEAM IN USE: the command list comes from $TT_VERIFY_TEST_COMMANDS_FILE (never a Full run)"; fi

  say "  system tools:"
  for tool in git lsof curl node shasum ps df; do
    where="$(command -v "$tool" 2>/dev/null)"
    if [ -n "$where" ]; then
      say "    $tool: $where"
    else
      say "    $tool: MISSING"
      problems="$problems${problems:+; }system tool $tool is missing"
    fi
  done
  if ! command -v cargo >/dev/null 2>&1 && ! command -v rustup >/dev/null 2>&1; then
    problems="$problems${problems:+; }neither cargo nor rustup is installed (install rustup from https://rustup.rs)"
  fi

  found_config=""
  dir="$repo"
  while :; do
    for file in config.toml config; do
      [ -e "$dir/.cargo/$file" ] && found_config="$found_config $dir/.cargo/$file"
    done
    [ "$dir" = / ] && break
    dir="$(dirname "$dir")"
  done
  if [ -n "${CARGO_HOME-}" ]; then
    for file in config.toml config; do
      [ -e "$CARGO_HOME/$file" ] && found_config="$found_config $CARGO_HOME/$file"
    done
  fi
  env_found="$(env | grep -E '^(CARGO_TARGET_DIR|RUSTFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_BUILD_[A-Za-z0-9_]*)=' | cut -d= -f1 | tr '\n' ' ')"
  if [ -n "$found_config" ] || [ -n "$env_found" ]; then
    CARGO_CONFIG_TEXT="a Cargo configuration applies:${found_config:+ file(s)$found_config;}${env_found:+ variable(s) set: $env_found}"
    say "  Cargo configuration: $CARGO_CONFIG_TEXT"
    problems="$problems${problems:+; }$CARGO_CONFIG_TEXT"
  else
    CARGO_CONFIG_TEXT="none applies: no .cargo/config(.toml) in $repo or any parent folder, and CARGO_TARGET_DIR, RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS and CARGO_BUILD_* are unset"
    say "  Cargo configuration: $CARGO_CONFIG_TEXT"
  fi
  say "  reused from the machine, not from the checkout: the installed tools and Cargo's download cache (${CARGO_HOME:-$HOME/.cargo}); the clone's build folder starts empty"

  avail_kb="$(df -Pk "$out_root" | awk 'NR == 2 { print $4 }')"
  need_kb=$((MIN_FREE_GB * 1048576))
  if [ "${avail_kb:-0}" -lt "$need_kb" ]; then
    say "  free disk: $((${avail_kb:-0} / 1048576)) GiB available under target/, $MIN_FREE_GB GiB required"
    problems="$problems${problems:+; }free disk is below the $MIN_FREE_GB GiB minimum ($((${avail_kb:-0} / 1048576)) GiB available; a fresh build needs about 11 GB; TT_VERIFY_MIN_FREE_GB changes the minimum)"
  else
    say "  free disk: $((avail_kb / 1048576)) GiB available under target/ (minimum $MIN_FREE_GB GiB)"
  fi

  NODE_MAJOR="$(node -p 'process.versions.node.split(".")[0]' 2>/dev/null || echo 0)"
  if [ "$skip_browser" = yes ]; then
    CHROME_STATE="omitted"
    say "  Chrome: not needed (--skip-browser)"
  elif [ -x "$CHROME_PATH" ] && [ -f "$CHROME_PATH" ]; then
    CHROME_STATE="found"
    CHROME_VERSION="$("$CHROME_PATH" --version 2>/dev/null | head -n 1)"
    say "  Chrome: ${CHROME_VERSION:-version not reported} ($CHROME_PATH); Node $NODE_MAJOR for the smoke (22 or later needed)"
  else
    CHROME_STATE="missing"
    say "  Chrome: NOT FOUND at $CHROME_PATH (step 9 will be not run; TT_VERIFY_CHROME names another)"
  fi

  TOOLS_BEFORE="$(probe_tools "$repo")"
  say "  tool versions before setup:"
  say_text "$TOOLS_BEFORE" "    "

  STATUS_BEFORE="$(git -C "$repo" status --short 2>/dev/null)"
  STATUS_CAPTURED=yes
  if [ -n "$STATUS_BEFORE" ]; then
    say "  git status --short of the working tree (before):"
    say_text "$STATUS_BEFORE" "    "
  else
    say "  git status --short of the working tree (before): clean"
  fi

  if [ -n "$problems" ]; then
    finish_step failed "$problems"
  else
    finish_step passed
  fi
}

# ---------------------------------------------------------------------------
# Step 2: clone
# ---------------------------------------------------------------------------

SAME_SCRIPT=""
SAME_SMOKE=""
SUMS_TEXT=""

step_2() {
  begin_step 2
  local got script_sum clone_script_sum smoke_sum clone_smoke_sum
  if ! git clone --quiet --no-checkout "$repo" "$work" >"$logs/clone.out" 2>"$logs/clone.err"; then
    show_log_tails clone
    finish_step failed "git clone of $repo failed"
    return 1
  fi
  if ! git -C "$work" -c advice.detachedHead=false checkout --quiet --detach "$sha" >>"$logs/clone.out" 2>>"$logs/clone.err"; then
    show_log_tails clone
    finish_step failed "git checkout of $sha in the clone failed"
    return 1
  fi
  got="$(git -C "$work" rev-parse HEAD)"
  say "  commit in the clone (git rev-parse HEAD): $got"
  say "  clone: $work"
  if [ "$got" != "$sha" ]; then
    finish_step failed "the clone is at $got, not at the commit asked for ($sha)"
    return 1
  fi
  if [ -e "$work/target" ]; then
    finish_step failed "the clone has a target/ folder before any build; the build folder must start empty"
    return 1
  fi
  say "  the clone's build folder starts empty (no target/)"
  HOOK_CARGO_SCRIPTS="$(find_online_hook_cargo)"
  if [ -n "$HOOK_CARGO_SCRIPTS" ]; then say "  Trunk hook(s) that run cargo without --offline: $HOOK_CARGO_SCRIPTS (Trunk's --offline does not reach them)"; fi
  if [ -n "$(git -C "$repo" status --short 2>/dev/null)" ]; then
    say "  note: the working tree has uncommitted changes; they are not part of what is verified"
  fi

  script_sum="$(sum_of "$script_path")"
  clone_script_sum="$(sum_of "$work/scripts/verify-clean-checkout.sh")"
  smoke_sum="$(sum_of "$repo/measure/delivery-smoke.mjs")"
  clone_smoke_sum="$(sum_of "$work/measure/delivery-smoke.mjs")"
  SAME_SCRIPT=no
  SAME_SMOKE=no
  [ -n "$script_sum" ] && [ "$script_sum" = "$clone_script_sum" ] && SAME_SCRIPT=yes
  [ -n "$smoke_sum" ] && [ "$smoke_sum" = "$clone_smoke_sum" ] && SAME_SMOKE=yes
  say "  this script (${script_sum:-no file}) equals the clone's copy (${clone_script_sum:-absent in the clone}): $SAME_SCRIPT"
  say "  the working tree's measure/delivery-smoke.mjs (${smoke_sum:-no file}) equals the clone's copy (${clone_smoke_sum:-absent in the clone}): $SAME_SMOKE"
  if [ "$SAME_SCRIPT" = no ] || [ "$SAME_SMOKE" = no ]; then
    say "  WARNING: not identical to the clone's copies; the clone's smoke file is the one that runs, and this run is not acceptable as AC6.1.5 evidence"
  fi
  SUMS_TEXT="script identical to the clone's: $SAME_SCRIPT; smoke file identical to the clone's: $SAME_SMOKE"
  finish_step passed
}

# ---------------------------------------------------------------------------
# Step 3: README parity (the clone's README, both ways, never executing README text)
# ---------------------------------------------------------------------------

# Prints, for each marked block of a README, "B <name> <marker line> <command lines>"
# and "L <name> <text>" for each of its lines, and "E <line> <problem>" for a bad marker.
# This is an awk program; nothing in it is for the shell.
# shellcheck disable=SC2016
PARITY_AWK='
BEGIN { state = 0 }
{
  line = $0
  if (state == 0) {
    if (line ~ /^<!-- delivery-step: [A-Za-z0-9_-]+ -->[ \t]*$/) {
      name = line
      sub(/^<!-- delivery-step: /, "", name)
      sub(/ -->[ \t]*$/, "", name)
      mark = NR
      state = 1
    } else if (line ~ /^<!--[ \t]*delivery-step/) {
      print "E " NR " malformed delivery-step marker: " line
    }
  } else if (state == 1) {
    if (line ~ /^```bash[ \t]*$/) { state = 2; count = 0 }
    else { print "E " mark " the marker for " name " is not immediately followed by a fenced bash block"; state = 0 }
  } else {
    if (line ~ /^```[ \t]*$/) { print "B " name " " mark " " count; state = 0 }
    else if (line !~ /^[ \t]*$/) { count++; print "L " name " " line }
  }
}
END {
  if (state == 1) print "E " mark " the marker for " name " is the last thing in the file"
  if (state == 2) print "E " mark " the block for " name " is never closed"
}
'

step_3() {
  begin_step 3
  local readme="$work/README.md" parsed problems=0 i name cmd blocks nblocks mark count text rest line bname bmark
  if [ ! -f "$readme" ]; then
    finish_step failed "the clone has no README.md"
    return 1
  fi
  parsed="$(awk "$PARITY_AWK" "$readme")"

  rest="$parsed"
  while [ -n "$rest" ]; do
    line="${rest%%$'\n'*}"
    if [ "$line" = "$rest" ]; then rest=""; else rest="${rest#*$'\n'}"; fi
    case "$line" in
      "E "*)
        say "    README parity: line ${line#E }" # "E <line> <problem>": the line number, then the problem
        problems=$((problems + 1))
        ;;
    esac
  done

  i=0
  while [ $i -lt ${#LIST_NAMES[@]} ]; do
    name="${LIST_NAMES[$i]}"
    cmd="${LIST_CMDS[$i]}"
    i=$((i + 1))
    blocks="$(printf '%s\n' "$parsed" | grep -E "^B $name ")"
    nblocks="$(printf '%s' "$blocks" | grep -c .)"
    if [ "$nblocks" -eq 0 ]; then
      say "    README parity: the script's command '$name' has no marked block in the clone's README"
      problems=$((problems + 1))
    elif [ "$nblocks" -gt 1 ]; then
      say "    README parity: block name '$name' is used twice (marker lines: $(printf '%s\n' "$blocks" | awk '{ printf "%s ", $3 }'))"
      problems=$((problems + 1))
    else
      rest="${blocks#"B $name "}" # "<marker line> <command lines>"
      mark="${rest%% *}"
      count="${rest#* }"
      if [ "$count" -ne 1 ]; then
        say "    README parity: block '$name' (README line $mark) holds $count command lines; it must hold exactly one"
        problems=$((problems + 1))
      else
        text="$(printf '%s\n' "$parsed" | grep -E "^L $name " | head -n 1)"
        text="${text#"L $name "}"
        if [ "$text" = "$cmd" ]; then
          say "    found word for word: '$name' (README line $mark): $cmd"
        else
          say "    README parity: the command for step '$name' differs (README line $mark). The script runs: $cmd -- the README has: $text"
          problems=$((problems + 1))
        fi
      fi
    fi
  done

  rest="$parsed"
  while [ -n "$rest" ]; do
    line="${rest%%$'\n'*}"
    if [ "$line" = "$rest" ]; then rest=""; else rest="${rest#*$'\n'}"; fi
    case "$line" in
      "B "*)
        bname="${line#B }"
        bname="${bname%% *}"
        bmark="${line#"B $bname "}"
        bmark="${bmark%% *}"
        if ! cmd_of "$bname" >/dev/null; then
          say "    README parity: the marked block '$bname' (README line $bmark) is not in the script's command list"
          problems=$((problems + 1))
        fi
        ;;
    esac
  done

  if [ "$problems" -gt 0 ]; then
    finish_step failed "README parity: $problems problem(s); the clone's README and the script's command list differ (listed above)"
    return 1
  fi
  finish_step passed
}

# ---------------------------------------------------------------------------
# Steps 4 and 5: setup and build
# ---------------------------------------------------------------------------

SETUP_RAN=no
SETUP_INSTALLED=""

step_4() {
  begin_step 4
  local env_file="$work/scripts/tool-versions.env" pinned mismatches
  if [ "$skip_setup" = yes ]; then
    say "  Setup: skipped (--skip-setup); the installed tools are used as they are"
    if [ -f "$env_file" ]; then
      pinned="$(pinned_versions "$env_file")"
      mismatches="$(version_mismatches "$pinned" "$TOOLS_BEFORE")"
      if [ -n "$mismatches" ]; then
        say "  WARNING: installed tools differ from scripts/tool-versions.env (setup omitted, so nothing was installed):"
        say_text "$mismatches" "    "
      fi
    fi
    finish_step omitted "--skip-setup"
    return 0
  fi
  run_listed_command setup || return 1
  SETUP_RAN=yes
  set_downloads setup "$(downloads_in_logs setup)"
  if grep -Eq 'syncing channel updates|latest update on' "$logs/setup.out" "$logs/setup.err" 2>/dev/null; then
    say "  network: rustup contacted the Rust distribution server (as documented)"
  fi
  TOOLS_AFTER="$(probe_tools "$work")"
  say "  tool versions after setup:"
  say_text "$TOOLS_AFTER" "    "
  if [ ! -f "$env_file" ]; then
    finish_step failed "the clone has no scripts/tool-versions.env to compare the installed versions with"
    return 1
  fi
  pinned="$(pinned_versions "$env_file")"
  mismatches="$(version_mismatches "$pinned" "$TOOLS_AFTER")"
  if [ -n "$mismatches" ]; then
    say_text "$mismatches" "    version differs: "
    finish_step failed "after setup an installed tool is not the version scripts/tool-versions.env pins"
    return 1
  fi
  if [ "$TOOLS_BEFORE" = "$TOOLS_AFTER" ]; then SETUP_INSTALLED="nothing changed"; else SETUP_INSTALLED="setup installed or changed a tool (the lists above differ)"; fi
  say "  setup result: $SETUP_INSTALLED; every pinned version is installed"
  finish_step passed
}

step_5() {
  begin_step 5
  run_listed_command build || return 1
  set_downloads build "$(downloads_in_logs build)"
  finish_step passed
}

# ---------------------------------------------------------------------------
# Step 6: the command line run (AC6.1.1)
# ---------------------------------------------------------------------------

# Reads the single result line of the AC6.1.1 request: one line, grid-result, range
# frames 0 to 96,000 (exclusive end), first nonzero ticks at 4,800 (1/5 beat) and
# 4,000 (1/6 beat). The result is {"kind":"grid-result","range":{"firstFrame":"0",
# "endFrameExclusive":"96000","frameCount":"96000"},"positions":[{"time":{"frame":
# "4800"},"divisions":[5]}, ...]}: the first position, in order, whose divisions
# include 5 (or 6) and whose time.frame is not "0". Prints "OK: ..." or "FAIL: ...".
PARSE_RESULT_JS='
const fs = require("fs");
const fail = (message) => { console.log("FAIL: " + message); process.exit(1); };
const text = fs.readFileSync(process.argv[1], "utf8");
const lines = text.split("\n");
if (lines.length !== 2 || lines[1] !== "" || lines[0] === "") {
  fail("expected exactly one result line on standard output, ended by a newline; got " + (text.length === 0 ? "nothing" : lines.filter((l) => l !== "").length + " non-empty line(s)"));
}
let result;
try { result = JSON.parse(lines[0]); } catch (error) { fail("the line is not JSON (" + error.message + ")"); }
if (result.kind !== "grid-result") fail("the line is not a grid-result (kind " + JSON.stringify(result.kind) + ")");
const range = result.range || {};
for (const [field, want] of [["firstFrame", "0"], ["endFrameExclusive", "96000"], ["frameCount", "96000"]]) {
  if (String(range[field]) !== want) fail("range." + field + " is " + JSON.stringify(range[field]) + ", expected " + want);
}
const positions = Array.isArray(result.positions) ? result.positions : [];
const firstNonzero = (division) => positions.find((p) => Array.isArray(p.divisions) && p.divisions.includes(division) && p.time && String(p.time.frame) !== "0");
const seen = [];
for (const [division, want, name] of [[5, "4800", "1/5 beat"], [6, "4000", "1/6 beat"]]) {
  const position = firstNonzero(division);
  if (!position) fail("no nonzero " + name + " tick in the result");
  if (String(position.time.frame) !== want) fail("the first nonzero " + name + " tick is at frame " + position.time.frame + ", expected " + want);
  seen.push(name + " at frame " + position.time.frame);
}
console.log("OK: firstFrame 0, endFrameExclusive 96000, frameCount 96000; first nonzero ticks: " + seen.join(", "));
'

CLI_VALUES=""

step_6() {
  begin_step 6
  local verdict errbytes
  run_listed_command cli-run || return 1
  set_downloads cli-run "$(downloads_in_logs cli-run)"
  errbytes="$(wc -c <"$logs/cli-run.err" | tr -d ' ')"
  if [ "$errbytes" -ne 0 ]; then
    show_log_tails cli-run
    finish_step failed "standard error is not empty ($errbytes bytes); the tool must write nothing there on success"
    return 1
  fi
  verdict="$(node -e "$PARSE_RESULT_JS" "$logs/cli-run.out" 2>&1)"
  if [ "${verdict#OK: }" = "$verdict" ]; then
    say "    AC6.1.1: $verdict"
    finish_step failed "AC6.1.1 result not as expected: ${verdict#FAIL: }"
    return 1
  fi
  CLI_VALUES="exit status 0; standard error empty; exactly one result line; ${verdict#OK: }"
  say "  AC6.1.1 values read: $CLI_VALUES"
  finish_step passed
}

# ---------------------------------------------------------------------------
# Step 7: the viewer build
# ---------------------------------------------------------------------------

step_7() {
  begin_step 7
  run_listed_command viewer-build || return 1
  set_downloads viewer-build "$(downloads_in_logs viewer-build)"
  finish_step passed
}

# ---------------------------------------------------------------------------
# Step 8: serve (own process group; any listener on the port refuses the run)
# ---------------------------------------------------------------------------

SERVE_PORT=""
SERVER_NOTE=""
PORT_FOREIGN=no

step_8() {
  begin_step 8
  local cmd limit started=$SECONDS port listeners pid group pgids mine listener status_file="$logs/serve.status"
  cmd="$(cmd_of serve)"
  limit="$(guard_of serve)"
  if ! grep -Eq '^[[:space:]]*addresses[[:space:]]*=[[:space:]]*\[[[:space:]]*"127\.0\.0\.1"[[:space:]]*\]' "$work/Trunk.toml" 2>/dev/null; then
    finish_step failed "the clone's Trunk.toml does not pin the server to 127.0.0.1 (addresses = [\"127.0.0.1\"]); the viewer must listen on the loopback address only"
    return 1
  fi
  port="$(sed -n 's/^[[:space:]]*port[[:space:]]*=[[:space:]]*\([0-9][0-9]*\).*/\1/p' "$work/Trunk.toml" | head -n 1)"
  if [ -z "$port" ]; then
    finish_step failed "the clone's Trunk.toml names no port"
    return 1
  fi
  SERVE_PORT="$port"
  say "  address: 127.0.0.1:$port (from the clone's Trunk.toml)"
  listeners="$(listeners_on "$port")"
  if [ -n "$listeners" ]; then
    PORT_FOREIGN=yes
    say "    what listens there:"
    say_text "$listeners" "      "
    finish_step failed "port $port is already in use; nothing was started (stop the other server, or whatever holds the port, and run again)"
    return 1
  fi
  say "  port $port is free (no listener on any address)"
  say "  command: $cmd"

  launch_group serve "$cmd"
  pid="$LAUNCH_PID"
  if [ -z "$pid" ]; then
    finish_step failed "the server command could not be started"
    return 1
  fi
  SERVER_PGID="$pid"
  group="$(ps -o pgid= -p "$pid" 2>/dev/null | tr -d ' ')"
  say "  server: pid $pid, process group ${group:-unknown}"
  if [ "$group" != "$pid" ]; then
    finish_step failed "the server did not get its own process group (pid $pid, group ${group:-unknown}); it cannot be stopped safely"
    return 1
  fi

  say "  waiting for http://127.0.0.1:$port/ to answer (hang guard $limit s; a first debug build can take minutes)"
  until curl -s -f -o /dev/null --noproxy '*' --max-time 2 "http://127.0.0.1:$port/"; do
    if [ -e "$status_file" ]; then
      show_log_tails serve
      finish_step failed "the server command ended (exit status $(cat "$status_file")) before it answered on port $port"
      return 1
    fi
    if [ $((SECONDS - started)) -ge "$limit" ]; then
      show_log_tails serve
      finish_step failed "hang guard fired: the server did not answer on port $port within $limit s (change the limit with $(guard_variable serve))"
      return 1
    fi
    sleep 0.3
  done
  say "  http://127.0.0.1:$port/ answered after $((SECONDS - started)) s"

  pgids=""
  mine=yes
  for listener in $(listener_pids_on "$port"); do
    group="$(ps -o pgid= -p "$listener" 2>/dev/null | tr -d ' ')"
    pgids="$pgids pid $listener in group ${group:-unknown};"
    [ "$group" = "$SERVER_PGID" ] || mine=no
  done
  if [ -z "$pgids" ]; then mine=no; fi
  say "  listener(s) on port $port:${pgids:- none found}"
  if [ "$mine" != yes ]; then
    finish_step failed "the listener that answers on port $port does not belong to the process group this run started ($SERVER_PGID)"
    return 1
  fi
  SERVER_NOTE="the answering listener belongs to the server's own process group $SERVER_PGID"
  say "  $SERVER_NOTE"
  finish_step passed
}

# ---------------------------------------------------------------------------
# Step 9: the browser smoke
# ---------------------------------------------------------------------------

SMOKE_NOTE=""
SMOKE_REASON=""

step_9() {
  begin_step 9
  local cmd reason line
  if [ "$skip_browser" = yes ]; then
    finish_step omitted "--skip-browser"
    return 0
  fi
  case "$(cmd_of serve)" in
    "trunk serve"*) SMOKE_NOTE="the smoke runs against what '$(cmd_of serve)' serves: Trunk's own debug build into dist/viewer of the clone, not the release build of step 7 ($(cmd_of viewer-build))" ;;
    *) SMOKE_NOTE="the smoke runs against what '$(cmd_of serve)' serves" ;;
  esac
  say "  build under test: $SMOKE_NOTE"
  if [ "$CHROME_STATE" != found ]; then
    SMOKE_REASON="no Chrome found at $CHROME_PATH (set TT_VERIFY_CHROME to a Chrome executable)"
    finish_step "not run" "$SMOKE_REASON"
    return 0
  fi
  if [ "$NODE_MAJOR" -lt 22 ]; then
    SMOKE_REASON="Node 22 or later is needed for the browser smoke (found Node $NODE_MAJOR)"
    finish_step "not run" "$SMOKE_REASON"
    return 0
  fi
  if [ ! -f "$work/measure/delivery-smoke.mjs" ]; then
    finish_step failed "the clone has no measure/delivery-smoke.mjs"
    return 1
  fi
  cmd="node measure/delivery-smoke.mjs --url http://127.0.0.1:$SERVE_PORT/ --viewer-dir dist/viewer"
  say "  command: $cmd (Chrome: ${CHROME_VERSION:-$CHROME_PATH})"
  export TT_VERIFY_CHROME="$CHROME_PATH"
  run_guarded smoke "$GUARD_SMOKE" "$cmd"
  say "  what the smoke printed:"
  say_file "$logs/smoke.out" "    | "
  say_file "$logs/smoke.err" "    | (stderr) "
  if [ "$GUARD_FIRED" = yes ]; then
    finish_step failed "hang guard fired: the smoke did not finish within $GUARD_SMOKE s and was stopped (change the limit with TT_VERIFY_SMOKE_TIMEOUT)"
    return 1
  fi
  case "$GUARD_STATUS" in
    0)
      finish_step passed
      ;;
    3)
      reason=""
      while IFS= read -r line; do
        case "$line" in "not run: "*) reason="${line#not run: }" ;; esac
      done <"$logs/smoke.out"
      SMOKE_REASON="${reason:-the smoke reported that it could not run (exit status 3)}"
      finish_step "not run" "$SMOKE_REASON"
      ;;
    *)
      finish_step failed "the smoke failed (exit status $GUARD_STATUS)"
      return 1
      ;;
  esac
  return 0
}

# ---------------------------------------------------------------------------
# Step 10: cleanup (only what this run started; the clone; the working tree)
# ---------------------------------------------------------------------------

WORKTREE_TEXT=""

any_failed() {
  local n=1
  while [ $n -le 10 ]; do
    [ "${RESULT[$n]}" = failed ] && return 0
    n=$((n + 1))
  done
  return 1
}

step_10() {
  begin_step 10
  local problems="" status_after dir pgid
  if [ -n "$SERVER_PGID" ]; then
    pgid="$SERVER_PGID"
    if stop_group "$pgid"; then
      say "  server process group $pgid: stopped (nothing of it is left running)"
    else
      say "  server process group $pgid: STILL RUNNING"
      problems="$problems${problems:+; }the server's process group $pgid is still running"
    fi
    SERVER_PGID=""
    set_downloads serve "$(downloads_in_logs serve)"
    if [ -n "$(listeners_on "$SERVE_PORT")" ]; then
      problems="$problems${problems:+; }something still listens on port $SERVE_PORT after the server was stopped"
      say "  port $SERVE_PORT: STILL IN USE"
    else
      say "  port $SERVE_PORT: free"
    fi
  elif [ "$PORT_FOREIGN" = yes ]; then
    say "  server: none was started; the process that held port $SERVE_PORT is not ours and was left alone"
  else
    say "  server: none was started by this run"
  fi

  if [ "$STATUS_CAPTURED" = yes ]; then
    status_after="$(git -C "$repo" status --short 2>/dev/null)"
    if [ "$status_after" = "$STATUS_BEFORE" ]; then
      WORKTREE_TEXT="unchanged (git status --short is the same as before the run)"
      say "  Working tree: unchanged"
    else
      WORKTREE_TEXT="CHANGED"
      say "  Working tree: CHANGED"
      say "  before:"
      say_text "${STATUS_BEFORE:-clean}" "    "
      say "  after:"
      say_text "${status_after:-clean}" "    "
      problems="$problems${problems:+; }the working tree changed during the run"
    fi
  fi

  if [ ! -d "$work" ]; then
    say "  clone: none was made"
  elif any_failed || [ -n "$problems" ]; then
    say "Clone kept for inspection: $work"
    say "  remove it by hand when you are done: rm -r $(printf '%q' "$work")"
  else
    case "$work" in
      "$out_root"/*/work) rm -rf "$work" ;;
    esac
    say "  clone removed: $work"
  fi
  for dir in "$out_root"/*/work; do
    [ -d "$dir" ] && [ "$dir" != "$work" ] && say "  kept clone from an earlier run: $dir (remove by hand: rm -r $(printf '%q' "$dir"))"
  done

  if [ -n "$problems" ]; then
    finish_step failed "$problems"
    return 1
  fi
  finish_step passed
}

# ---------------------------------------------------------------------------
# The summary and the exit status
# ---------------------------------------------------------------------------

list_with_result() { # <result> -> the step names with that result, joined by ", "
  local n=1 text=""
  while [ $n -le 10 ]; do
    [ "${RESULT[$n]}" = "$1" ] && text="$text${text:+, }${STEP_NAME[$n]}"
    n=$((n + 1))
  done
  printf '%s' "$text"
}

summary() {
  local n=1 step omitted notrun failed_n="" full_reasons="" result_line code=0 first_not_run=""
  say ""
  say "==> Summary"
  say "  step                  result        time"
  while [ $n -le 10 ]; do
    say "$(printf '  %2d %-16s %-12s %s' "$n" "${STEP_NAME[$n]}" "${RESULT[$n]}" "${TIMES[$n]:+$(format_time "${TIMES[$n]}")}")"
    [ -z "$failed_n" ] && [ "${RESULT[$n]}" = failed ] && failed_n=$n
    [ -z "$first_not_run" ] && [ "${RESULT[$n]}" = "not run" ] && first_not_run=$n
    n=$((n + 1))
  done
  say "  total: $(format_time "$SECONDS") (step times are recorded, never gated; only hang guards stop a stuck step)"
  say ""
  say "Commit verified: $sha"
  say "Repository: $repo"
  say "Machine: $(platform_text)"
  say "Chrome: ${CHROME_VERSION:-$CHROME_STATE}"
  say "Cargo configuration: ${CARGO_CONFIG_TEXT:-not checked}"
  say "Tool versions before setup:"
  say_text "${TOOLS_BEFORE:-not read}" "  "
  if [ "$SETUP_RAN" = yes ]; then
    say "Setup: ran ($SETUP_INSTALLED)"
    say "Tool versions after setup:"
    say_text "$TOOLS_AFTER" "  "
  elif [ "$skip_setup" = yes ]; then
    say "Setup: skipped (--skip-setup); no versions were read after setup"
  else
    say "Setup: did not run (an earlier step failed)"
  fi
  say "Downloads, per step (what the command was allowed to do, apart from what occurred in its logs):"
  for step in setup build cli-run viewer-build serve; do
    if [ -z "$(get_downloads "$step")" ]; then
      say "  downloads $step: allowed: $(downloads_allowed "$step"); occurred: not run"
    else
      say "  downloads $step: allowed: $(downloads_allowed "$step"); occurred: $(get_downloads "$step")"
    fi
  done
  say "  (setup contacts the Rust distribution server even when the toolchain is installed; a command without --offline may download a crate that the Cargo cache lacks)"
  say "AC6.1.1 values read: ${CLI_VALUES:-not read (step 6 did not pass)}"
  say "Server: ${SERVER_NOTE:-no answering server was confirmed}${SERVE_PORT:+ (127.0.0.1:$SERVE_PORT)}"
  say "Browser smoke build: ${SMOKE_NOTE:-the smoke did not run}"
  say "Checksums: ${SUMS_TEXT:-not read (step 2 did not pass)}"
  say "Working tree: ${WORKTREE_TEXT:-not compared}"
  if [ "$STATUS_CAPTURED" != yes ]; then
    say "Working tree before the run: not read"
  elif [ -n "$STATUS_BEFORE" ]; then
    say "Working tree before the run: has uncommitted changes (listed in step 1; they are not part of what is verified)"
  else
    say "Working tree before the run: clean"
  fi
  say "Report: $REPORT"

  omitted="$(list_with_result omitted)"
  notrun="$(list_with_result "not run")"
  if [ -n "$failed_n" ]; then full_reasons="step $failed_n ${STEP_NAME[$failed_n]} failed"; fi
  if [ -n "$omitted" ]; then full_reasons="$full_reasons${full_reasons:+; }omitted: $omitted"; fi
  if [ -n "$notrun" ]; then full_reasons="$full_reasons${full_reasons:+; }not run: $notrun"; fi
  if [ "$TEST_LIST" = yes ]; then full_reasons="$full_reasons${full_reasons:+; }test command list in use; never AC6.1.5 evidence"; fi
  if [ "$SAME_SCRIPT" = no ]; then full_reasons="$full_reasons${full_reasons:+; }this script differs from the clone's copy; not acceptable as AC6.1.5 evidence"; fi
  if [ "$SAME_SMOKE" = no ]; then full_reasons="$full_reasons${full_reasons:+; }the smoke file differs from the clone's copy; not acceptable as AC6.1.5 evidence"; fi
  say ""
  if [ -z "$full_reasons" ]; then say "Full run: yes"; else say "Full run: no ($full_reasons)"; fi
  say "Steps that ran and passed: $(list_with_result passed)"

  if [ -n "$failed_n" ]; then
    result_line="FAILED at step $failed_n ${STEP_NAME[$failed_n]}"
    code=1
  elif [ -n "$first_not_run" ]; then
    result_line="NOT A PASS: step ${STEP_NAME[$first_not_run]} not run: ${REASON[$first_not_run]}"
    code=3
  elif [ -n "$omitted" ]; then
    result_line="passed with omitted step: $omitted"
  else
    result_line="passed"
  fi
  say "Result: $result_line"
  return "$code"
}

# ---------------------------------------------------------------------------
# Run
# ---------------------------------------------------------------------------

run_step() { # <number>
  case "$1" in
    1) step_1 ;;
    2) step_2 ;;
    3) step_3 ;;
    4) step_4 ;;
    5) step_5 ;;
    6) step_6 ;;
    7) step_7 ;;
    8) step_8 ;;
    9) step_9 ;;
  esac
}

say "verify-clean-checkout: commit $sha"
say "  report: $REPORT"

n=1
while [ $n -le 9 ]; do
  run_step "$n"
  [ "${RESULT[$n]}" = failed ] && break
  n=$((n + 1))
done
step_10
summary
status=$?
exit "$status"
