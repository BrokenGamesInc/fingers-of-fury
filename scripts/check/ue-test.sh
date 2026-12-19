#!/usr/bin/env bash
# usage: scripts/check/ue-test.sh (fails when an automation test under Project. fails, or none runs, in the Development editor)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
# shellcheck source=scripts/ue.sh
source scripts/ue.sh
ue_ready || exit 0
ue_build Editor Development || { echo "the Editor Development build failed (log above)"; exit 1; }
ue_tests Development
