#!/usr/bin/env bash
# Install the canonical eyes1te release onto the local PATH.
#
# The repository build/ directory is reproducible output and is wiped by
# scripts/build-release.sh, so the release is copied to a stable location and
# linked from the PATH directory. A symlink keeps the installed path resolving
# to the same inode, which preserves the macOS Screen Recording identity that
# TCC grants per binary.
#
# Usage:
#   ops/install.sh                     install to ~/.local
#   EYES1TE_PREFIX=/opt/eyes1te ops/install.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BINARY="$ROOT/build/eyes1te"
if [[ ! -x "$BINARY" ]]; then
  echo "[eyes1te] no release binary found; run scripts/build-release.sh first" >&2
  exit 1
fi

PREFIX="${EYES1TE_PREFIX:-$HOME/.local}"
OPT_DIR="$PREFIX/opt/eyes1te"
BIN_DIR="$PREFIX/bin"

mkdir -p "$OPT_DIR" "$BIN_DIR"
install -m 0755 "$BINARY" "$OPT_DIR/eyes1te"
ln -sfn "$OPT_DIR/eyes1te" "$BIN_DIR/eyes1te"

echo "[eyes1te] installed $OPT_DIR/eyes1te"
echo "[eyes1te] linked    $BIN_DIR/eyes1te"
"$BIN_DIR/eyes1te" --version
