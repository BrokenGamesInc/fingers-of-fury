#!/usr/bin/env bash
# usage: scripts/check/ue-build.sh (fails when a build listed in quality/unreal-builds.txt fails: unity, non-unity without PCH, shipping)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
# shellcheck source=scripts/ue.sh
source scripts/ue.sh
ue_ready || exit 0
while read -r kind config extra; do
  [ -n "$kind" ] || continue
  read -ra flags <<< "$extra"
  echo "== $kind $config ${flags[*]}"
  ue_build "$kind" "$config" "${flags[@]}" || { echo "the $kind $config build failed (log above)"; exit 1; }
done < quality/unreal-builds.txt
