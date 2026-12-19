#!/usr/bin/env bash
# usage: scripts/fake-engine.sh <dir> [pass|fail-build|fail-sanitize|fail-tests|fail-data] (a stub engine that logs its arguments, to test scripts/ue.sh)
set -euo pipefail
dir=${1:-} mode=${2:-pass}
[ -n "$dir" ] || { echo "usage: scripts/fake-engine.sh <dir> [pass|fail-build|fail-sanitize|fail-tests|fail-data]"; exit 2; }
command -v cygpath > /dev/null && dir=$(cygpath -u "$dir")
mkdir -p "$dir/Engine/Build/BatchFiles/Linux" "$dir/Engine/Binaries/Linux"
build=$dir/Engine/Build/BatchFiles/Linux/Build.sh
editor=$dir/Engine/Binaries/Linux/UnrealEditor-Cmd
printf '#!/usr/bin/env bash\nset -euo pipefail\nmode=%s\nroot=%s\n' "$mode" "$dir" | tee "$build" > "$editor"
cat >> "$build" <<'STUB'
echo "UBT $*"
case $mode:$* in fail-build:* | fail-sanitize:*-Enable*) exit 1 ;; esac
case $* in *GenerateClangDatabase*) printf '[]\n' > "$root/compile_commands.json" ;; esac
STUB
cat >> "$editor" <<'STUB'
echo "editor $*"
report=""
for arg; do case $arg in -ReportExportPath=*) report=${arg#*=} ;; esac; done
state=Success passed=1 failed=0
if [ "$mode" = fail-tests ]; then state=Fail passed=0 failed=1; fi
if [ -n "$report" ]; then
  mkdir -p "$report"
  printf '{"succeeded": %d, "succeededWithWarnings": 0, "failed": %d, "notRun": 0, "tests": [{"fullTestPath": "Project.Fake.Add", "state": "%s"}]}
' "$passed" "$failed" "$state" > "$report/index.json"
fi
case $mode:$* in fail-data:*-run=DataValidation*) exit 1 ;; esac
STUB
chmod +x "$build" "$editor"
case $(uname -s) in MINGW* | MSYS* | CYGWIN*)
  mkdir -p "$dir/Engine/Build/BatchFiles" "$dir/Engine/Binaries/Win64"
  printf '#!/usr/bin/env bash\nset -euo pipefail\nmode=%s\nroot=%s\n' "$mode" "$dir" > "$dir/Engine/Build/BatchFiles/Build.bat"
  printf '#!/usr/bin/env bash\nset -euo pipefail\nmode=%s\nroot=%s\n' "$mode" "$dir" > "$dir/Engine/Binaries/Win64/UnrealEditor-Cmd.exe"
  cat >> "$dir/Engine/Build/BatchFiles/Build.bat" <<'STUB'
echo "UBT $*"
case $mode:$* in fail-build:* | fail-sanitize:*-Enable*) exit 1 ;; esac
case $* in *GenerateClangDatabase*) printf '[]\n' > "$root/compile_commands.json" ;; esac
STUB
  cat >> "$dir/Engine/Binaries/Win64/UnrealEditor-Cmd.exe" <<'STUB'
echo "editor $*"
report=""
for arg; do case $arg in -ReportExportPath=*) report=${arg#*=} ;; esac; done
state=Success passed=1 failed=0
if [ "$mode" = fail-tests ]; then state=Fail passed=0 failed=1; fi
if [ -n "$report" ]; then
  mkdir -p "$report"
  printf '{"succeeded": %d, "succeededWithWarnings": 0, "failed": %d, "notRun": 0, "tests": [{"fullTestPath": "Project.Fake.Add", "state": "%s"}]}\n' "$passed" "$failed" "$state" > "$report/index.json"
fi
case $mode:$* in fail-data:*-run=DataValidation*) exit 1 ;; esac
STUB
  chmod +x "$dir/Engine/Build/BatchFiles/Build.bat" "$dir/Engine/Binaries/Win64/UnrealEditor-Cmd.exe"
  ;;
esac
echo "UE_ROOT=$dir"
