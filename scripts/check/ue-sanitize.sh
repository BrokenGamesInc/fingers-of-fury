#!/usr/bin/env bash
# usage: scripts/check/ue-sanitize.sh (fails when an automation test fails under a sanitizer listed in quality/unreal-sanitizers.txt)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
# shellcheck source=scripts/ue.sh
source scripts/ue.sh
ue_ready || exit 0
while read -r sanitizer; do
  [ -n "$sanitizer" ] || continue
  echo "== $sanitizer"
  ue_build Editor Development "-Enable$sanitizer" || { echo "the $sanitizer build failed (log above)"; exit 1; }
  ue_tests "$sanitizer"
done < quality/unreal-sanitizers.txt
