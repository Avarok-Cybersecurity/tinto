#!/usr/bin/env bash
# Runs colored 3.1.1's own integration test (tests/ansi_term_compat.rs) and examples,
# unmodified, against tinto, following docs/spec/test-suite.md.
#
# The files are fetched at the v3.1.1 commit into a scratch package whose `colored`
# dependency is tinto under a rename, so `use colored::*;` resolves to tinto. They are never
# committed and are not meant to be read: only pass/fail lines and whether each example's
# output is byte-identical to colored's own are reported.
#
# Usage: compat/run-upstream-suite.sh <work-dir> [--release]
set -euo pipefail

COMMIT=5204a26619e10fda0adc77f07588811d6102a40d # tag v3.1.1
BASE="https://raw.githubusercontent.com/colored-rs/colored/${COMMIT}"
EXAMPLES=(as_error control custom_colors dynamic_colors most_simple nested_colors)

work=${1:?usage: run-upstream-suite.sh <work-dir> [--release]}
profile=${2:-}
root=$(cd "$(dirname "$0")/.." && pwd)
export CLICOLOR_FORCE=1 COLORTERM=truecolor

# harness <dir> <dependency line>: a package holding the fetched files.
harness() {
  mkdir -p "$1/src" "$1/tests" "$1/examples"
  : > "$1/src/lib.rs"
  cat > "$1/Cargo.toml" <<TOML
[package]
name = "colored-compat-harness"
version = "0.0.0"
edition = "2021"
publish = false

[dev-dependencies]
$2
ansiterm = "0.12"

[workspace]
TOML
  curl -fsSL --retry 3 -A tinto-ci -o "$1/tests/ansi_term_compat.rs" "$BASE/tests/ansi_term_compat.rs"
  for e in "${EXAMPLES[@]}"; do
    curl -fsSL --retry 3 -A tinto-ci -o "$1/examples/$e.rs" "$BASE/examples/$e.rs"
  done
}

harness "$work/tinto" "colored = { package = \"tinto\", path = \"${root}\" }"
harness "$work/oracle" 'colored = "=3.1.1"'

status=0
cd "$work/tinto"
for threads in "" "--test-threads=1"; do
  echo "::group::tinto ${profile} ${threads}"
  if ! cargo test $profile --tests --examples -- $threads 2>&1 | grep -E '^(test |test result|error|failures:|---- )'; then status=1; fi
  if ! cargo test -q $profile --tests --examples -- $threads >/dev/null 2>&1; then
    echo "FAILED: tests ${profile} ${threads}"
    status=1
  fi
  echo "::endgroup::"
done

for e in "${EXAMPLES[@]}"; do
  (cd "$work/tinto" && cargo run -q $profile --example "$e" > "$work/tinto-$e.out" 2>&1) || echo "exit status $?" >> "$work/tinto-$e.out"
  (cd "$work/oracle" && cargo run -q $profile --example "$e" > "$work/oracle-$e.out" 2>&1) || echo "exit status $?" >> "$work/oracle-$e.out"
  if cmp -s "$work/tinto-$e.out" "$work/oracle-$e.out"; then
    echo "example $e: identical output"
  else
    echo "FAILED: example $e output differs from colored 3.1.1"
    status=1
  fi
done
exit $status
