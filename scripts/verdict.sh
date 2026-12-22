#!/usr/bin/env bash
# usage: scripts/verdict.sh tree | save <tree> <pass|fail> <detail> | check <commit>... (keeps what verify.sh full found for each tree, and fails a commit with no pass)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
store=$(git rev-parse --git-common-dir)/verdicts
case ${1:-} in
  tree)
    changed=$(git status --porcelain)
    [ -n "$changed" ] || git rev-parse 'HEAD^{tree}'
    ;;
  save)
    mkdir -p "$store"
    printf '%s\t%s\t%s\n' "$3" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$4" > "$store/$2"
    ;;
  check)
    shift
    bad=0
    for commit in "$@"; do
      tree=$(git rev-parse "$commit^{tree}")
      result=none when='' detail=''
      [ ! -f "$store/$tree" ] || IFS=$'\t' read -r result when detail < "$store/$tree"
      case $result in
        pass) echo "${commit:0:12}: passed $when ($detail)" ;;
        none) echo "${commit:0:12}: not tested: check it out clean and run scripts/verify.sh full"; bad=1 ;;
        *) echo "${commit:0:12}: failed $when ($detail)"; bad=1 ;;
      esac
    done
    exit $bad
    ;;
  *) echo 'usage: scripts/verdict.sh tree | save <tree> <pass|fail> <detail> | check <commit>...'; exit 2 ;;
esac
