#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

export MACOSX_DEPLOYMENT_TARGET=14.0

cargo fmt --all -- --check
cargo test --locked --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo build --locked --release

rm -rf "$ROOT/build"
mkdir -p "$ROOT/build"
cp "$ROOT/target/release/eyes1te" "$ROOT/build/eyes1te"
chmod 755 "$ROOT/build/eyes1te"
strip -x "$ROOT/build/eyes1te"
codesign --force --sign - "$ROOT/build/eyes1te" >/dev/null 2>&1

(
  cd "$ROOT/build"
  shasum -a 256 eyes1te > SHA256SUMS
)

{
  printf 'eyes1te version: %s\n' "$("$ROOT/build/eyes1te" --version)"
  printf 'git revision: %s\n' "$(git rev-parse HEAD 2>/dev/null || printf 'uncommitted')"
  printf 'rustc: %s\n' "$(rustc --version)"
  printf 'cargo: %s\n' "$(cargo --version)"
  printf 'host: %s\n' "$(rustc -vV | sed -n 's/^host: //p')"
  printf 'deployment target: %s\n' "$MACOSX_DEPLOYMENT_TARGET"
  printf 'built at (UTC): %s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
  printf '\nlinked libraries:\n'
  otool -L "$ROOT/build/eyes1te"
} > "$ROOT/build/BUILD-INFO.txt"

printf 'Canonical release written to %s/build\n' "$ROOT"
