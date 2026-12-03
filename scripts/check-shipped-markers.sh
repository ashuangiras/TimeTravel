#!/usr/bin/env bash
# The shipped-viewer marker check of the recorded mode (Bolt 8, unit U7; security
# design S4, NFR10.4, functional spec M4 and V5).
#
#   bash scripts/check-shipped-markers.sh <folder>
#
# Searches every file under <folder> (binary files included: a WebAssembly module
# is searched as text) for
#
#   (a) a fixed list of the recorded mode's strings, matched case-insensitively:
#       the banner, message and start-up texts, the source-line, console-line and
#       extra-line texts, the activation name and the extra-folder variable name;
#   (b) every fixture name, read at check time from the stems of the .json files in
#       fixtures/grid/ and fixtures/viewer/.
#
# A hit fails the check and prints the string and the file. It cannot pass by being
# empty: it fails when the fixed list is empty, when either fixture folder cannot
# be read, or when it finds fewer than 18 fixture names (the 16 of U4 and the 2 of
# U7), so scripts/check.sh alone catches a broken list. A fixture name that is
# also an ordinary word in the shipped files would need a named exemption with its
# reason (none exists), never dropping the check.
#
# Exit status: 0 nothing found; 1 a hit or a broken list; 2 a usage error.
#
# The test seam (used by scripts/test-check-shipped-markers.sh; scripts/check.sh
# unsets it, so it can never weaken the real check): TT_MARKERS_LIST_FILE (a file
# with one fixed string per line, instead of the built-in list), TT_MARKERS_GRID_DIR
# and TT_MARKERS_VIEWER_DIR (the two fixture folders). A run that uses any of them
# says so.
set -u

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"

if [ "$#" -ne 1 ]; then
  echo "usage: bash scripts/check-shipped-markers.sh <folder>" >&2
  exit 2
fi
folder="$1"
if [ ! -d "$folder" ]; then
  echo "check-shipped-markers: $folder is not a folder that can be searched." >&2
  exit 1
fi

grid_dir="${TT_MARKERS_GRID_DIR:-$root/fixtures/grid}"
viewer_dir="${TT_MARKERS_VIEWER_DIR:-$root/fixtures/viewer}"
if [ -n "${TT_MARKERS_LIST_FILE:-}" ] || [ -n "${TT_MARKERS_GRID_DIR:-}" ] || [ -n "${TT_MARKERS_VIEWER_DIR:-}" ]; then
  echo "check-shipped-markers: test seam in use (list file: ${TT_MARKERS_LIST_FILE:-built-in}, folders: $grid_dir and $viewer_dir)"
fi

# The fixed list, one string a line.
fixed_list() {
  if [ -n "${TT_MARKERS_LIST_FILE:-}" ]; then
    cat "$TT_MARKERS_LIST_FILE" 2>/dev/null
    return
  fi
  printf '%s\n' \
    "RECORDED RESPONSE" \
    "No recorded response" \
    "Recorded responses could not be loaded" \
    "Source: recorded response" \
    "recorded mode: no recorded response matches" \
    "Also from:" \
    "timetravelRecorded" \
    "TT_RECORDED_EXTRA_DIR"
}

fixed_count=0
fixed_strings=""
# The lists are walked with a for loop over a variable split at newlines, never a
# here-document (one of 512 bytes or more never finishes on the reference
# machine's bash 5.2, and these lists have no size limit). Empty lines vanish in
# the split; a line keeps its spaces.
nl=$'\n'
fixed_raw="$(fixed_list)"
set -f
IFS="$nl"
for line in $fixed_raw; do
  fixed_count=$((fixed_count + 1))
  fixed_strings="$fixed_strings$line$nl"
done
unset IFS
set +f
if [ "$fixed_count" -eq 0 ]; then
  echo "check-shipped-markers: the fixed list is empty, so the check would prove nothing." >&2
  exit 1
fi

# The fixture names: the stems of the .json files of both folders.
names=""
name_count=0
for fixtures in "$grid_dir" "$viewer_dir"; do
  if [ ! -d "$fixtures" ] || [ ! -r "$fixtures" ]; then
    echo "check-shipped-markers: the fixture folder $fixtures cannot be read, so the fixture names are unknown." >&2
    exit 1
  fi
  for file in "$fixtures"/*.json; do
    [ -f "$file" ] || continue
    stem="$(basename "$file" .json)"
    names="$names$stem
"
    name_count=$((name_count + 1))
  done
done
if [ "$name_count" -lt 18 ]; then
  echo "check-shipped-markers: found $name_count fixture names, fewer than 18 (the 16 of U4 and the 2 of U7), so the check would prove too little." >&2
  exit 1
fi

bad=0
search() { # <label> <strings, one a line>
  local label="$1" strings="$2" wanted hits
  set -f
  IFS="$nl"
  for wanted in $strings; do
    hits="$(grep -rliaF -e "$wanted" "$folder" 2>/dev/null)"
    if [ -n "$hits" ]; then
      echo "check-shipped-markers: $label \"$wanted\" is in a file of the shipped viewer:" >&2
      echo "$hits" | sed 's/^/  /' >&2
      bad=1
    fi
  done
  unset IFS
  set +f
}
search "the recorded mode's string" "$fixed_strings"
search "the fixture name" "$names"

if [ "$bad" -ne 0 ]; then
  exit 1
fi
echo "  $folder contains none of the recorded mode's $fixed_count fixed strings and none of the $name_count fixture names (searched case-insensitively, binary files included)"
exit 0
