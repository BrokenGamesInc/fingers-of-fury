#!/usr/bin/env bash
# usage: scripts/install-hooks.sh (points git at .githooks: none before a commit; before a push, hygiene, secrets and the saved verify full result)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
git config core.hooksPath .githooks
echo "hooks on: $(git config core.hooksPath)"
