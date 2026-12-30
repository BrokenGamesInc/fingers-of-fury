#!/usr/bin/env bash
# usage: scripts/push.sh (pushes the branch, trying again on a network error; the pre-push hook runs the quick checks)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
branch=$(git rev-parse --abbrev-ref HEAD)
for wait in 2 4 8 16; do
  git push -u origin "$branch" && exit 0
  sleep "$wait"
done
exit 1
