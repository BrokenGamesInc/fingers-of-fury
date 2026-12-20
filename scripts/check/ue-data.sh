#!/usr/bin/env bash
# usage: scripts/check/ue-data.sh (fails when the DataValidation commandlet reports an asset error)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
# shellcheck source=scripts/ue.sh
source scripts/ue.sh
ue_ready || exit 0
ue_build Editor Development || { echo "the Editor Development build failed (log above)"; exit 1; }
ue_editor -run=DataValidation || { echo "asset errors above: open them in the editor or run the DataValidation commandlet"; exit 1; }
