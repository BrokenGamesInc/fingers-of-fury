#!/usr/bin/env bash
# usage: scripts/push.sh [base-ref] (pushes a branch whose saved verify.sh full result is a pass)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
base=${1:-origin/main}
branch=$(git rev-parse --abbrev-ref HEAD)
scripts/verdict.sh check HEAD
scripts/check-hygiene.sh "$base"
for wait in 2 4 8 16; do
  git push -u origin "$branch" && exit 0
  sleep "$wait"
done
exit 1
