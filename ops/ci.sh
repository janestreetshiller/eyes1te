#!/usr/bin/env bash
# Local verification: no GitHub Actions, registered runner, or hosted minutes.
# The historical workflow is disabled; this script remains directly runnable.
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
