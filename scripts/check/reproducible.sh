#!/usr/bin/env bash
# usage: scripts/check/reproducible.sh (fails when two clean release builds of a workspace binary differ)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
[ -f Cargo.toml ] || { echo "skip: no Cargo.toml"; exit 0; }
mapfile -t bins < <(scripts/workspace.py bins)
[ ${#bins[@]} -gt 0 ] || { echo "skip: no binaries in the workspace"; exit 0; }
out=target/reproducible
# WHY: the two builds use dirs of one length, so the path the binary carries is the same length in both
one=$out/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
two=$out/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
declare -A first
bad=0
for round in 0 1; do
  if [ "$round" -eq 0 ]; then dir=$one; else dir=$two; fi
  rm -rf "$dir"
  cargo build --release --workspace --locked --target-dir "$dir" --quiet
  for bin in "${bins[@]}"; do
    exe=$dir/release/$bin
    [ -f "$exe" ] || exe=$exe.exe
    sum=$(sha256sum < "$exe")
    if [ "$round" -eq 0 ]; then first[$bin]=$sum; elif [ "${first[$bin]}" != "$sum" ]; then echo "$bin: two clean release builds differ"; bad=1; fi
  done
done
exit $bad
