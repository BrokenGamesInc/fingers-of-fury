#!/usr/bin/env bash
# usage: scripts/check/cpp-tidy.sh (fails on a clang-tidy finding in a Source or Plugins file of compile_commands.json, which UBT writes when UE_ROOT is set)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.c' '*.cc' '*.cpp' '*.cxx' ':!**/ThirdParty/**' ':!**/Intermediate/**')
[ ${#files[@]} -gt 0 ] || { echo "skip: no C++ files"; exit 0; }
if [ ! -f compile_commands.json ]; then
  # shellcheck source=scripts/ue.sh
  source scripts/ue.sh
  ue_ready || { echo "skip: no compile_commands.json"; exit 0; }
  case $(uname -s) in
    MINGW* | MSYS* | CYGWIN*) bash "$UE_BATCH" -mode=GenerateClangDatabase "-Project=$UE_PROJECT" "$(ue_target Editor)" "$UE_HOST" Development ;;
    *) "$UE_BATCH" -mode=GenerateClangDatabase "-Project=$UE_PROJECT" "$(ue_target Editor)" "$UE_HOST" Development ;;
  esac
  cp "$UE_ROOT/compile_commands.json" compile_commands.json
fi
need run-clang-tidy.py
run-clang-tidy.py -p . -quiet "^$PWD/(Source|Plugins)/(?!.*/(ThirdParty|Intermediate)/)"
