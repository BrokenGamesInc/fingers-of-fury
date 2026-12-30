#!/usr/bin/env bash
# usage: scripts/install-hooks.sh (points git at .githooks: quick checks before a commit and before a push; the full ones are CI's)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
git config core.hooksPath .githooks
echo "hooks on: $(git config core.hooksPath)"
