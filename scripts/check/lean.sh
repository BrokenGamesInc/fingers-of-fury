#!/usr/bin/env bash
# usage: scripts/check/lean.sh (fails on sorry or admit, trusted code outside quality/axioms.txt, a failing lake build, or a claimed theorem resting on an axiom outside quality/lean-axioms.txt)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mapfile -t proofs < <(git ls-files --cached --others --exclude-standard '*.lean')
[ ${#proofs[@]} -gt 0 ] || { echo "skip: no Lean files"; exit 0; }
bad=0
if grep -nwE 'sorry|admit|sorryAx' "${proofs[@]}"; then
  echo "placeholders above: finish the proof or drop the claim"; bad=1
fi
reviewed=""
[ ! -f quality/axioms.txt ] || reviewed=$(awk 'NF && !/^#/ { print $1 }' quality/axioms.txt)
for f in "${proofs[@]}"; do
  if grep -qxF "$f" <<< "$reviewed"; then continue; fi
  if grep -nHE '^\s*(private |protected )?axiom\b|\b(native_decide|bv_decide|implemented_by|extern)\b' "$f"; then
    echo "trusted code above: prove it in the kernel, or list $f with the reason in quality/axioms.txt"; bad=1
  fi
done
if [ -f lakefile.lean ] || [ -f lakefile.toml ]; then
  for pin in lean-toolchain lake-manifest.json; do
    [ -f "$pin" ] || { echo "$pin is missing: pin Lean and lock the proof dependencies"; bad=1; }
  done
  command -v lake > /dev/null || { echo "lake is missing: install elan, which reads lean-toolchain"; exit 1; }
  lake build || bad=1
  claimed=$(grep -Ev '^(#|$)' quality/theorems.txt || [ $? -eq 1 ])
  [ -n "$claimed" ] || { echo "quality/theorems.txt lists no theorem: list each one the project claims"; bad=1; }
  audit=$(mktemp -d)
  trap 'rm -rf "$audit"' EXIT
  scripts/lean_axioms.py source quality/theorems.txt > "$audit/Audit.lean"
  lake env lean "$audit/Audit.lean" > "$audit/out" 2>&1 || { cat "$audit/out"; bad=1; }
  scripts/lean_axioms.py check quality/theorems.txt quality/lean-axioms.txt "$audit/out" || bad=1
fi
exit $bad
