#!/usr/bin/env bash
# usage: scripts/verify.sh [fast|full|deep|all] [base-ref]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
group=${1:-full}
base=${2:-origin/main}
fast="fmt ascii markers comments prose logging modes shell python actions sizes skips spaces wiring pr secrets spelling toml markdown yaml editorconfig complexity dupes patterns semgrep powershell cpp-format deviations pins changelog"
full="$fast selftest toolchain msrv levels unsafe clippy purity test doc fuzz coverage ratchet machete deny audit vet semver snapshots miri loom lean cpp-tidy ue-build ue-test ue-data mutants"
deep="fuzz mutants kani reproducible hardening ue-sanitize scorecard"
case "$group" in
  fast) checks=$fast ;;
  full) checks=$full ;;
  deep) checks=$deep ;;
  all) checks=$(tr ' ' '\n' <<< "$full $deep" | awk '!seen[$0]++' | tr '\n' ' ') ;;
  *) echo "unknown group $group: use fast, full, deep or all"; exit 2 ;;
esac
known=no
if git rev-parse --verify --quiet "$base^{commit}" > /dev/null; then known=yes; checks="commits $checks"; fi
tested='' check=setup finished=no
case $group in full | all) tested=$(scripts/verdict.sh tree) ;; esac
saved() {
  local result=fail detail="$group at $check"
  [ "$finished" = no ] || result=pass detail=$group
  case $group in full | all) ;; *) return 0 ;; esac
  if [ -z "$tested" ] || [ "$(scripts/verdict.sh tree)" != "$tested" ]; then
    echo "result not saved: commit everything first, and change no file while it runs"
    return 0
  fi
  scripts/verdict.sh save "$tested" "$result" "$detail"
  echo "result saved: $result ($detail)"
}
trap saved EXIT
case $group:$tested in full: | all:) echo "uncommitted or untracked files: the result will not be saved" ;; esac
for check in $checks; do
  echo "== $check"
  case $check:$group:$known in
    commits:*) scripts/check/commits.sh "$base" ;;
    mutants:full:yes) scripts/check/mutants.sh --diff "$base" ;;
    fuzz:full:*) scripts/check/fuzz.sh 10 ;;
    fuzz:*) scripts/check/fuzz.sh 300 ;;
    *) "scripts/check/$check.sh" ;;
  esac
done
finished=yes
echo "== all of: $checks"
