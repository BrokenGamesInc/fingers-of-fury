#!/usr/bin/env bash
# usage: source scripts/ue.sh (Unreal helpers: ue_ready, ue_build, ue_editor, ue_tests; UE_ROOT is the engine folder)
set -euo pipefail
ue_ready() {
  mapfile -t projects < <(find . -maxdepth 1 -name '*.uproject')
  [ ${#projects[@]} -gt 0 ] || { echo "skip: no .uproject"; return 1; }
  [ ${#projects[@]} -eq 1 ] || { echo "more than one .uproject in the repo root"; exit 2; }
  [ -n "${UE_ROOT:-}" ] || { echo "skip: UE_ROOT is not set; the unreal CI job runs this"; return 1; }
  [ -d "$UE_ROOT/Engine" ] || { echo "UE_ROOT=$UE_ROOT has no Engine folder"; exit 2; }
  UE_NAME=$(basename "${projects[0]}" .uproject)
  case $(uname -s) in
    Linux) UE_HOST=Linux UE_BATCH=$UE_ROOT/Engine/Build/BatchFiles/Linux/Build.sh UE_EDITOR=$UE_ROOT/Engine/Binaries/Linux/UnrealEditor-Cmd ;;
    Darwin) UE_HOST=Mac UE_BATCH=$UE_ROOT/Engine/Build/BatchFiles/Mac/Build.sh UE_EDITOR=$UE_ROOT/Engine/Binaries/Mac/UnrealEditor-Cmd ;;
    *) UE_HOST=Win64 UE_BATCH=$UE_ROOT/Engine/Build/BatchFiles/Build.bat UE_EDITOR=$UE_ROOT/Engine/Binaries/Win64/UnrealEditor-Cmd.exe ;;
  esac
  UE_PROJECT=$(ue_path "$PWD/$UE_NAME.uproject")
  export UE_NAME UE_HOST UE_BATCH UE_EDITOR UE_PROJECT
}
ue_path() {
  if command -v cygpath > /dev/null; then cygpath -w "$1"; else printf '%s\n' "$1"; fi
}
ue_target() {
  case $1 in
    Game) echo "$UE_NAME" ;;
    Editor | Client | Server) echo "$UE_NAME$1" ;;
    *) echo "unknown target kind $1: use Game, Editor, Client or Server" >&2; exit 2 ;;
  esac
}
ue_build() {
  local kind=$1 config=$2
  shift 2
  case $(uname -s) in
    MINGW* | MSYS* | CYGWIN*) bash "$UE_BATCH" "$(ue_target "$kind")" "$UE_HOST" "$config" "-Project=$UE_PROJECT" -WaitMutex -NoHotReloadFromIDE "$@" ;;
    *) "$UE_BATCH" "$(ue_target "$kind")" "$UE_HOST" "$config" "-Project=$UE_PROJECT" -WaitMutex -NoHotReloadFromIDE "$@" ;;
  esac
}
ue_editor() {
  case $(uname -s) in
    MINGW* | MSYS* | CYGWIN*) bash "$UE_EDITOR" "$UE_PROJECT" -unattended -nopause -nullrhi -nosound -nosplash -stdout -FullStdOutLogOutput "$@" ;;
    *) "$UE_EDITOR" "$UE_PROJECT" -unattended -nopause -nullrhi -nosound -nosplash -stdout -FullStdOutLogOutput "$@" ;;
  esac
}
ue_tests() {
  local report=$PWD/Saved/Automation/$1
  rm -rf "$report"
  local status=0
  ue_editor "-ExecCmds=Automation RunTests Project;Quit" "-ReportExportPath=$(ue_path "$report")" "-TestExit=Automation Test Queue Empty" || status=$?
  [ "$status" -eq 0 ] || echo "the editor exited with $status; the report below decides"
  scripts/ue_report.py "$report"
}
