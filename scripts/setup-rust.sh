#!/usr/bin/env bash
# usage: scripts/setup-rust.sh (installs the toolchain rust-toolchain.toml pins and, on Linux, the ALSA library the sound crate links)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
[ -f Cargo.toml ] || { echo "skip: no Cargo.toml"; exit 0; }
if [ "$(uname -s)" = Linux ] && ! dpkg -s libasound2-dev > /dev/null 2>&1; then
  sudo apt-get update
  sudo apt-get install --yes libasound2-dev
fi
rustup toolchain install
