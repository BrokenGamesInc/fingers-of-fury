#!/usr/bin/env bash
# usage: scripts/check/cpp-format.sh (fails on C++ that clang-format would change, with the Unreal layout in .clang-format)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.h' '*.hpp' '*.inl' '*.c' '*.cc' '*.cpp' '*.cxx' ':!**/ThirdParty/**' ':!**/Intermediate/**')
[ ${#files[@]} -gt 0 ] || { echo "skip: no C++ files"; exit 0; }
need clang-format
clang-format --dry-run --Werror "${files[@]}" || { echo "unformatted C++ above: clang-format -i <file>"; exit 1; }
