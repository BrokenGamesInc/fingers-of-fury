#!/usr/bin/env bash
# usage: scripts/publish-release.sh <tag> <commit> [dir] (publishes the packages in dir, default dist, with SHA256SUMS)
set -euo pipefail
tag=${1:?tag} commit=${2:?commit} dir=${3:-dist}
cd "$(git rev-parse --show-toplevel)/$dir"
cat ./*.sha256 > SHA256SUMS
rm ./*.sha256
gh release create "$tag" ./*.tar.gz ./*.zip SHA256SUMS --target "$commit" --title "$tag" --generate-notes
