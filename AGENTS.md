# eyes1te

Rust terminal dashboard and screen-capture tool (toolchain pinned to 1.98.1). Agents use it to prove app behavior with captures.

## Layout
- `src/` — app; `src/perception.rs` — capture analysis
- `scripts/build-release.sh` — release build; `build/SHA256SUMS` — release checksums
- `deny.toml` — dependency policy

## Checks (CI: `.github/workflows/ci.yml`)
```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
./scripts/build-release.sh && (cd build && shasum -a 256 -c SHA256SUMS)
```
