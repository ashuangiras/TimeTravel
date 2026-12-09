#!/usr/bin/env bash
# Verifies, from a standalone Cargo package, that the documented stable API of
# `timetravel-exact` is enough for a real outside caller (decision D8).
#
# It builds `target/exact-example/` (inside the project, outside the workspace,
# removed at the end): a package with its own empty `[workspace]` table whose
# manifest names exactly one dependency, `timetravel-exact` by path, and whose
# `src/main.rs` is `crates/timetravel-exact/examples/downstream.rs`. The
# workspace `Cargo.lock` is copied in to pin the versions. Then:
#   (a) the package's direct dependency list is `timetravel-exact` and nothing else;
#   (b) the example names no engine, contract or support-tier item;
#   (c) `cargo run --offline` prints exactly the three expected lines;
#   (d) `num-bigint v0.5.1` is reached only through `timetravel-exact`.
#
# Usage: bash scripts/verify-exact-example.sh   (offline; a few seconds)
set -u

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
pkg="$root/target/exact-example"
source_example="$root/crates/timetravel-exact/examples/downstream.rs"
crate_manifest="$root/crates/timetravel-exact/Cargo.toml"

cleanup() {
  rm -rf "$pkg"
}
trap cleanup EXIT

fail() {
  echo "verify-exact-example: FAILED: $1" >&2
  exit 1
}

if [ ! -f "$crate_manifest" ]; then
  fail "crates/timetravel-exact/Cargo.toml does not exist (the crate is not there yet)"
fi
if [ ! -f "$source_example" ]; then
  fail "crates/timetravel-exact/examples/downstream.rs does not exist (the example is not there yet)"
fi
if [ ! -f "$root/Cargo.lock" ]; then
  fail "the workspace Cargo.lock is missing"
fi

rm -rf "$pkg"
mkdir -p "$pkg/src" || fail "cannot create $pkg"
{
  printf '%s\n' '[package]'
  printf '%s\n' 'name = "exact-example-run"'
  printf '%s\n' 'version = "0.1.0"'
  printf '%s\n' 'edition = "2024"'
  printf '%s\n' 'publish = false'
  printf '\n%s\n' '[workspace]'
  printf '\n%s\n' '[dependencies]'
  printf '%s\n' 'timetravel-exact = { path = "../../crates/timetravel-exact" }'
} > "$pkg/Cargo.toml" || fail "cannot write the package manifest"
cp "$source_example" "$pkg/src/main.rs" || fail "cannot copy the example"
cp "$root/Cargo.lock" "$pkg/Cargo.lock" || fail "cannot copy Cargo.lock"
export CARGO_TARGET_DIR="$pkg/target"

# (a) one direct dependency. The first cargo call adds the package to its copy of
# the lock, so the later calls print nothing but their result.
(cd "$pkg" && cargo metadata --offline --quiet --format-version 1 > /dev/null) \
  || fail "(a) cargo cannot resolve the package offline (see the messages above)"
direct="$(cd "$pkg" && cargo tree --depth 1 --prefix none --offline)" \
  || fail "(a) cargo tree failed (see the messages above)"
count="$(printf '%s\n' "$direct" | grep -c .)"
first="$(printf '%s\n' "$direct" | sed -n '1p')"
second="$(printf '%s\n' "$direct" | sed -n '2p')"
case "$first" in "exact-example-run "*) ;; *) fail "(a) the first line is not the package itself: $first" ;; esac
case "$second" in "timetravel-exact "*) ;; *) fail "(a) the only dependency is not timetravel-exact: $second" ;; esac
if [ "$count" -ne 2 ]; then
  fail "(a) expected the package and one dependency, got $count lines: $direct"
fi
echo "verify-exact-example: (a) the package depends on timetravel-exact alone: ok"

# (b) the example uses the stable tier only. The support-tier names are read from
# the crate itself (every item that follows `#[doc(hidden)]` in `src/lib.rs`), so
# a support-tier item added later is covered; a fixed list stays as a floor.
exact_lib="$root/crates/timetravel-exact/src/lib.rs"
hidden="$(awk '/#\[doc\(hidden\)\]/ { h = 1; next }
  h && /pub / { line = $0; sub(/.*(struct|enum|fn|const|type) +/, "", line);
    if (match(line, /^[A-Za-z_0-9]+/)) { print substr(line, RSTART, RLENGTH) }
    h = 0 }' "$exact_lib")"
for must in FramePosition SplitTime WIDE_FORCED from_split_time distance; do
  printf '%s\n' "$hidden" | grep -qx "$must" \
    || fail "(b) the support-tier list read from $exact_lib lacks $must (the search is not working)"
done
for word in timetravel_engine timetravel_contract FramePosition SplitTime WIDE_FORCED \
  from_split_time to_split_time floor_u64 floor_i64 ceil_u64 ceil_i64 distance $hidden; do
  if grep -n -w -F -- "$word" "$pkg/src/main.rs" > /dev/null; then
    fail "(b) the example names '$word', which is not in the stable tier"
  fi
done
echo "verify-exact-example: (b) the example names no engine, contract or support-tier item: ok"

# (c) the program builds and prints the three expected lines.
actual="$(cd "$pkg" && cargo run --offline --quiet)" \
  || fail "(c) cargo run failed (see the messages above)"
expected="$(printf '%s\n%s\n%s' \
  'frames per quarter: 21600' \
  '1/3 + 1/6 = 1/2' \
  'wide intermediate refused as an output, reduced result kept: true')"
if [ "$actual" != "$expected" ]; then
  fail "(c) unexpected output:
$actual
--- expected:
$expected"
fi
echo "verify-exact-example: (c) the program prints the three expected lines: ok"

# (d) num-bigint v0.5.1 only below timetravel-exact.
inverse="$(cd "$pkg" && cargo tree --offline --invert num-bigint --depth 1 --prefix none)" \
  || fail "(d) cargo tree --invert num-bigint failed (see the messages above)"
head_line="$(printf '%s\n' "$inverse" | sed -n '1p')"
case "$head_line" in "num-bigint v0.5.1"*) ;; *) fail "(d) expected num-bigint v0.5.1, got: $head_line" ;; esac
dependents="$(printf '%s\n' "$inverse" | sed '1d' | grep -c .)"
others="$(printf '%s\n' "$inverse" | sed '1d' | grep -v '^timetravel-exact ' | grep -c .)"
if [ "$dependents" -lt 1 ] || [ "$others" -ne 0 ]; then
  fail "(d) num-bigint is reached through something other than timetravel-exact: $inverse"
fi
echo "verify-exact-example: (d) num-bigint v0.5.1 is reached only through timetravel-exact: ok"

echo "verify-exact-example: ok"
