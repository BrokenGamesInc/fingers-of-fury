#!/usr/bin/env bash
# usage: scripts/check/powershell.sh (fails on a PowerShell file short of its header (see scripts/ps_header.py) or with a PSScriptAnalyzer finding)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.ps1' '*.psm1')
[ ${#files[@]} -gt 0 ] || { echo "skip: no PowerShell scripts"; exit 0; }
bad=0
scripts/ps_header.py "${files[@]}" || bad=1
need pwsh
for f in "${files[@]}"; do
  pwsh -NoProfile -NonInteractive -Command "Invoke-ScriptAnalyzer -Path '$f' -Severity Warning,Error -EnableExit" || bad=1
done
exit $bad
