#!/usr/bin/env bash
set -euo pipefail

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "[eyes1te] fmt + test + clippy + release build..."
bash scripts/build-release.sh
echo "[eyes1te] build complete."
