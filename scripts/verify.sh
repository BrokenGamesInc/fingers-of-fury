#!/usr/bin/env bash
# usage: scripts/verify.sh [quick|fast|full|deep|all] [base-ref]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
group=${1:-full}
base=${2:-origin/main}
fast="fmt ascii markers comments prose logging modes shell python actions sizes skips spaces wiring pr secrets spelling toml markdown yaml editorconfig complexity dupes patterns semgrep powershell cpp-format deviations pins changelog code-only private"
quick="fmt ascii markers comments prose logging sizes skips spaces secrets spelling toml markdown yaml editorconfig changelog code-only private"
full="$fast toolchain msrv levels unsafe clippy purity test doc fuzz coverage ratchet machete deny audit vet semver snapshots miri loom lean cpp-tidy ue-build ue-test ue-data mutants selftest"
deep="fuzz mutants kani reproducible hardening ue-sanitize scorecard"
case "$group" in
  quick) checks=$quick ;;
  fast) checks=$fast ;;
  full) checks=$full ;;
  deep) checks=$deep ;;
  all) checks=$(tr ' ' '\n' <<< "$full $deep" | awk '!seen[$0]++' | tr '\n' ' ') ;;
  *) echo "unknown group $group: use quick, fast, full, deep or all"; exit 2 ;;
esac
known=no
if git rev-parse --verify --quiet "$base^{commit}" > /dev/null; then known=yes; fi
if [ $known = yes ] && [ "$group" != quick ]; then checks="commits $checks"; fi
failed=''
for check in $checks; do
  echo "== $check"
  case $check:$group:$known in
    commits:*) scripts/check/commits.sh "$base" ;;
    mutants:full:yes) scripts/check/mutants.sh --diff "$base" ;;
    fuzz:full:*) scripts/check/fuzz.sh 10 ;;
    fuzz:*) scripts/check/fuzz.sh 300 ;;
    *:quick:*) "scripts/check/$check.sh" || failed+=" $check" ;;
    *) "scripts/check/$check.sh" ;;
  esac
done
[ -z "$failed" ] || { echo "== failed:$failed"; exit 1; }
echo "== all of: $checks"
