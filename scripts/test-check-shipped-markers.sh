#!/usr/bin/env bash
# The tests of scripts/check-shipped-markers.sh, the shipped-viewer marker check
# of the recorded mode (Bolt 8, unit U7; security design S4, NFR10.4). Run by hand
# and at the Bolt checkpoint; NOT run by scripts/check.sh, whose time aim is
# untouched (NFR8.1).
#
#   bash scripts/test-check-shipped-markers.sh
#
# What the script under test does: it searches every file under the folder it is
# given (binary files included) for a fixed list of the recorded mode's strings
# and for every fixture name (the stems of the files in fixtures/grid/ and
# fixtures/viewer/), case-insensitively, and fails naming the string and the file.
# It cannot pass by being empty: it fails when the fixed list is empty, when a
# fixture folder cannot be read, or when it finds fewer than 18 fixture names.
#
# The test seam (documented in the script's header; check.sh unsets it): the
# environment variables TT_MARKERS_LIST_FILE (a file with one fixed string per
# line, instead of the built-in list), TT_MARKERS_GRID_DIR and
# TT_MARKERS_VIEWER_DIR (the two fixture folders). Each case builds its own
# scratch folders under target/marker-tests/ and needs no build and no network.
#
# Exit status: 0 when every case passes, 1 otherwise. TT_KEEP_TESTS=1 keeps the
# scratch folder (target/marker-tests/run-<pid>).
#
# NOTE: every here-document in this file stays under 500 bytes (a longer one
# never finishes on the reference machine's bash 5.2.37).
set -u

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
sut="$here/check-shipped-markers.sh"
sandbox="$root/target/marker-tests/run-$$"

# What the developer's shell exports must not leak into the cases.
unset TT_MARKERS_LIST_FILE TT_MARKERS_GRID_DIR TT_MARKERS_VIEWER_DIR

passed=0
failed=0
failures=""

ok() { passed=$((passed + 1)); echo "  ok    $1"; }
bad() { failed=$((failed + 1)); failures="$failures
  - $1"; echo "  FAIL  $1: $2"; }

# A fixture folder holding `count` files named <prefix>-<n>.json.
make_names() { # <dir> <prefix> <count>
  mkdir -p "$1"
  local n=1
  while [ "$n" -le "$3" ]; do
    printf '{}\n' >"$1/$2-$n.json"
    n=$((n + 1))
  done
}

# The two fixture folders of a clean setup: 16 + 2 = 18 names.
setup_folders() { # <case dir>
  make_names "$1/grid" "grid-fixture" 16
  make_names "$1/viewer" "viewer-fixture" 2
  printf '%s\n' "RECORDED RESPONSE" "Also from:" >"$1/list.txt"
}

# A shipped-viewer folder with ordinary files.
make_shipped() { # <dir>
  mkdir -p "$1/sub"
  printf '%s\n' "<html>the viewer</html>" >"$1/index.html"
  printf '%s\n' "console.log('hello');" >"$1/sub/app.js"
}

# run <case dir> <folder to search>: the script under test with the seam pointing
# at the case's own lists; its output in $out and its status in $status. Every run
# is under a hang guard: a script still running after $limit seconds (20 unless
# TT_MARKERS_TEST_LIMIT says otherwise) is stopped, $status is 124 and $out says so.
# Waiting polls the process, so no timer is left behind.
limit="${TT_MARKERS_TEST_LIMIT:-20}"
run() {
  local outfile="$1/output.txt" pid started=$SECONDS hung=0
  TT_MARKERS_LIST_FILE="$1/list.txt" TT_MARKERS_GRID_DIR="$1/grid" TT_MARKERS_VIEWER_DIR="$1/viewer" bash "$sut" "$2" >"$outfile" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    if [ $((SECONDS - started)) -ge "$limit" ]; then
      kill "$pid" 2>/dev/null
      hung=1
      break
    fi
    sleep 0.1
  done
  wait "$pid" 2>/dev/null
  status=$?
  out="$(cat "$outfile")"
  if [ "$hung" -eq 1 ]; then
    status=124
    out="HUNG: the script was still running after $limit seconds and was stopped. $out"
  fi
}

new_case() { # <name>; makes $dir with clean folders
  dir="$sandbox/$1"
  mkdir -p "$dir"
  setup_folders "$dir"
  make_shipped "$dir/shipped"
}

expect_status() { # <name> <wanted status>
  if [ "$status" -eq "$2" ]; then return 0; fi
  bad "$1" "exit status $status, wanted $2 (output: $(echo "$out" | head -3 | tr '\n' ' '))"
  return 1
}

echo "check-shipped-markers.sh tests (scratch: ${sandbox#"$root"/})"

# ---------------------------------------------------------------------------
# A clean folder passes
# ---------------------------------------------------------------------------
new_case clean
run "$dir" "$dir/shipped"
if expect_status "a clean copy passes" 0; then
  case "$out" in
    *"fixture names"*) ok "a clean copy passes, and says how many fixture names it searched for" ;;
    *) bad "a clean copy passes" "it did not say how many fixture names it searched for: $out" ;;
  esac
fi

# ---------------------------------------------------------------------------
# A planted string or fixture name fails, naming both
# ---------------------------------------------------------------------------
new_case fixed-string
printf '%s\n' "x RECORDED RESPONSE y" >"$dir/shipped/sub/planted.js"
run "$dir" "$dir/shipped"
if expect_status "a planted fixed-list string fails" 1; then
  case "$out" in
    *"RECORDED RESPONSE"*planted.js* | *planted.js*"RECORDED RESPONSE"*) ok "a planted fixed-list string fails, naming the string and the file" ;;
    *) bad "a planted fixed-list string fails" "it did not name the string and the file: $out" ;;
  esac
fi

new_case fixture-name
printf '%s\n' "see viewer-fixture-2 here" >"$dir/shipped/index.html"
run "$dir" "$dir/shipped"
if expect_status "a planted fixture name fails" 1; then
  case "$out" in
    *"viewer-fixture-2"*index.html* | *index.html*"viewer-fixture-2"*) ok "a planted fixture name fails, naming the name and the file" ;;
    *) bad "a planted fixture name fails" "it did not name the name and the file: $out" ;;
  esac
fi

new_case both
printf '%s\n' "Also from: x" >"$dir/shipped/a.js"
printf '%s\n' "grid-fixture-7" >"$dir/shipped/b.js"
run "$dir" "$dir/shipped"
if expect_status "a planted string and a planted name both fail" 1; then
  case "$out" in
    *"Also from:"*a.js*) case "$out" in
      *grid-fixture-7*b.js*) ok "one run names the string with its file and the fixture name with its file" ;;
      *) bad "a planted string and a planted name" "the fixture name was not named with its file: $out" ;;
    esac ;;
    *) bad "a planted string and a planted name" "the string was not named with its file: $out" ;;
  esac
fi

new_case case-insensitive
printf '%s\n' "a recorded response here" >"$dir/shipped/lower.js"
printf '%s\n' "GRID-FIXTURE-3" >"$dir/shipped/upper.js"
run "$dir" "$dir/shipped"
if expect_status "matching is case-insensitive" 1; then
  case "$out" in
    *lower.js*) case "$out" in
      *upper.js*) ok "matching is case-insensitive for the fixed list and for fixture names" ;;
      *) bad "case-insensitive fixture name" "GRID-FIXTURE-3 was not found: $out" ;;
    esac ;;
    *) bad "case-insensitive fixed string" "'recorded response' was not found: $out" ;;
  esac
fi

new_case binary
printf 'AB\000CD Also from: EF\000GH\n' >"$dir/shipped/sub/app.wasm"
run "$dir" "$dir/shipped"
if expect_status "a string inside a binary file is found" 1; then
  case "$out" in
    *app.wasm*) ok "a string inside a binary file (a .wasm, with NUL bytes) is found" ;;
    *) bad "a string inside a binary file" "app.wasm was not named: $out" ;;
  esac
fi

new_case nested
mkdir -p "$dir/shipped/a/b/c"
printf '%s\n' "viewer-fixture-1" >"$dir/shipped/a/b/c/deep.txt"
run "$dir" "$dir/shipped"
if expect_status "a planted name in a nested folder fails" 1; then
  case "$out" in
    *deep.txt*) ok "every file under the folder is searched, nested ones too" ;;
    *) bad "a planted name in a nested folder" "deep.txt was not named: $out" ;;
  esac
fi

# ---------------------------------------------------------------------------
# Long lists: the lists have no size limit (a here-document of 512 bytes or more
# never finishes on the reference machine's bash 5.2, so none may carry a list)
# ---------------------------------------------------------------------------
# 60 long fixture names (about 3,000 bytes as a list) and 40 long fixed strings
# (about 2,500 bytes as a list), all absent from the shipped folder.
make_long_case() { # <name>
  new_case "$1"
  make_names "$dir/grid" "a-long-fixture-name-that-makes-the-list-long" 60
  local n=1
  : >"$dir/list.txt"
  while [ "$n" -le 40 ]; do
    printf '%s\n' "a long fixed string number $n that is never in a viewer file" >>"$dir/list.txt"
    n=$((n + 1))
  done
}

make_long_case long-clean
run "$dir" "$dir/shipped"
if expect_status "long lists, nothing planted, pass" 0; then
  case "$out" in
    *"78 fixture names"*) ok "60 long names and 40 long strings (over 2,000 bytes each) pass, and all 78 names were searched" ;;
    *) bad "long lists, nothing planted" "it did not say 78 fixture names: $out" ;;
  esac
fi

make_long_case long-last-name
printf '%s\n' "x a-long-fixture-name-that-makes-the-list-long-60 y" >"$dir/shipped/sub/planted.js"
run "$dir" "$dir/shipped"
if expect_status "the last of 60 long names planted fails" 1; then
  case "$out" in
    *"a-long-fixture-name-that-makes-the-list-long-60"*planted.js*) ok "the last of 60 long names is searched too: a plant fails, naming the name and the file" ;;
    *) bad "the last of 60 long names" "it did not name the name and the file: $out" ;;
  esac
fi

make_long_case long-last-string
printf '%s\n' "x a long fixed string number 40 that is never in a viewer file y" >"$dir/shipped/index.html"
run "$dir" "$dir/shipped"
if expect_status "the last of 40 long strings planted fails" 1; then
  case "$out" in
    *"fixed string number 40"*index.html*) ok "the last of 40 long fixed strings is searched too: a plant fails, naming the string and the file" ;;
    *) bad "the last of 40 long strings" "it did not name the string and the file: $out" ;;
  esac
fi

# ---------------------------------------------------------------------------
# It cannot pass by being empty
# ---------------------------------------------------------------------------
new_case empty-list
: >"$dir/list.txt"
run "$dir" "$dir/shipped"
if expect_status "an empty fixed list fails" 1; then
  case "$out" in
    *empty*) ok "an empty fixed list fails and says the list is empty" ;;
    *) bad "an empty fixed list fails" "it did not say the list is empty: $out" ;;
  esac
fi

new_case grid-unreadable
rm -r "$dir/grid"
run "$dir" "$dir/shipped"
if expect_status "an unreadable fixtures/grid folder fails" 1; then
  case "$out" in
    *"$dir/grid"*) ok "an unreadable fixtures/grid folder fails, naming the folder" ;;
    *) bad "an unreadable grid folder" "it did not name $dir/grid: $out" ;;
  esac
fi

new_case viewer-unreadable
rm -r "$dir/viewer"
run "$dir" "$dir/shipped"
if expect_status "an unreadable fixtures/viewer folder fails" 1; then
  case "$out" in
    *"$dir/viewer"*) ok "an unreadable fixtures/viewer folder fails, naming the folder" ;;
    *) bad "an unreadable viewer folder" "it did not name $dir/viewer: $out" ;;
  esac
fi

new_case few-names
rm -r "$dir/grid"
make_names "$dir/grid" "grid-fixture" 5
run "$dir" "$dir/shipped"
if expect_status "fewer than 18 fixture names fails" 1; then
  case "$out" in
    *"fewer than 18"*) ok "fewer than 18 fixture names (7 here) fails, saying so" ;;
    *) bad "fewer than 18 fixture names" "it did not say fewer than 18: $out" ;;
  esac
fi

new_case exactly-18
run "$dir" "$dir/shipped"
expect_status "exactly 18 fixture names is enough" 0 && ok "exactly 18 fixture names (16 and 2) is enough"

# ---------------------------------------------------------------------------
# The command's own early failures
# ---------------------------------------------------------------------------
new_case usage
out="$(bash "$sut" 2>&1)"
status=$?
if expect_status "no folder is a usage error" 2; then
  case "$out" in
    *usage*) ok "no folder given is a usage error (exit 2) that prints the usage" ;;
    *) bad "usage" "it did not print the usage: $out" ;;
  esac
fi

new_case missing-folder
run "$dir" "$dir/no-such-folder"
expect_status "a folder that does not exist fails" 1 && ok "a folder to search that does not exist fails (it never passes on nothing)"

# ---------------------------------------------------------------------------
# The repository's own folders
# ---------------------------------------------------------------------------
count=0
for folder in "$root/fixtures/grid" "$root/fixtures/viewer"; do
  if [ -d "$folder" ]; then
    n="$(find "$folder" -maxdepth 1 -name '*.json' | wc -l | tr -d ' ')"
    count=$((count + n))
  fi
done
if [ "$count" -ge 18 ]; then
  ok "the repository's two fixture folders hold $count names (16 of U4 and the 2 of U7)"
else
  bad "the repository's fixture folders" "they hold $count names, fewer than 18 (the two pin fixtures are made in Step 8)"
fi

echo
if [ "${TT_KEEP_TESTS:-}" != "1" ]; then rm -rf "$sandbox"; fi
echo "check-shipped-markers.sh tests: $passed passed, $failed failed"
if [ "$failed" -gt 0 ]; then
  echo "failed:$failures"
  exit 1
fi
exit 0
