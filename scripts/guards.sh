#!/usr/bin/env bash
# CI guards: every tracked source file is at most 250 lines; the crate root denies unsafe code
# and the only unsafe code is the Windows console call in src/windows.rs, which allows it
# explicitly and justifies it with a SAFETY comment.
set -euo pipefail
limit=250
offenders=0
fail() { echo "::error$1::$2"; offenders=$((offenders + 1)); }
while IFS= read -r file; do
  lines=$(wc -l < "$file" | tr -d '[:space:]')
  if [ "$lines" -gt "$limit" ]; then
    fail " file=${file}" "${file} has ${lines} lines (limit ${limit})"
  fi
done < <(git ls-files '*.rs' '*.mjs' '*.sh' '*.yml' '*.md' ':!:CHANGELOG.md')
grep -q '^#!\[deny(unsafe_code)\]$' src/lib.rs || fail " file=src/lib.rs" "src/lib.rs lacks #![deny(unsafe_code)]"
if git grep -n -E 'forbid\(unsafe_code\)|allow\(unsafe_code\)|warn\(unsafe_code\)' -- 'src/*.rs' ':!:src/windows.rs' | grep .; then
  fail "" "unsafe_code is relaxed outside src/windows.rs"
fi
if git grep -n -E '\bunsafe\b' -- 'src/*.rs' ':!:src/windows.rs' | grep -v '^src/lib.rs:[0-9]*:#!\[deny(unsafe_code)\]$'; then
  fail "" "the word unsafe appears in crate sources outside src/windows.rs"
fi
if [ -f src/windows.rs ]; then
  grep -q '^#!\[allow(unsafe_code)\]$' src/windows.rs || fail " file=src/windows.rs" "src/windows.rs must allow unsafe_code explicitly"
  blocks=$(grep -c -E '\bunsafe *\{' src/windows.rs || true)
  safety=$(grep -c '// SAFETY:' src/windows.rs || true)
  [ "$blocks" -le "$safety" ] || fail " file=src/windows.rs" "every unsafe block in src/windows.rs needs a SAFETY comment (${blocks} blocks, ${safety} comments)"
fi
[ "$offenders" -eq 0 ] || { echo "${offenders} guard failure(s)"; exit 1; }
echo "guards: all clear"
