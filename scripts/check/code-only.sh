#!/usr/bin/env bash
# usage: scripts/check/code-only.sh (fails on a doc or agent file, such as docs/, .claude/ or Markdown beyond LICENSE, README.md, SECURITY.md and CHANGELOG.md: this repo is public and holds code only)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
scripts/code_only.py
