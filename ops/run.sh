#!/usr/bin/env bash
set -euo pipefail

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "[eyes1te] running from release build..."
exec "./build/eyes1te" "$@"
