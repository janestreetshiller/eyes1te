#!/usr/bin/env bash
# Shared local and CI gates. This mirrors .github/workflows/ci.yml step for
# step, so the local result and the remote result answer the same question.
#
# Usage:
#   ops/ci.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export CARGO_TERM_COLOR=always
export MACOSX_DEPLOYMENT_TARGET=14.0

step() {
  echo "==> $*"
  "$@"
}

step cargo fmt --all -- --check
step cargo check --locked --all-targets
step cargo test --locked --all-targets
step cargo clippy --locked --all-targets --all-features -- -D warnings
step ./scripts/build-release.sh
step sh -c 'cd build && shasum -a 256 -c SHA256SUMS'

echo "All local gates passed."
