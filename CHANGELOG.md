# Changelog

All notable changes are documented here. The format follows Keep a Changelog principles.

## [Unreleased]

### Added

- A capture overlay in the terminal dashboard. `c` captures display 0 and opens a modal that shows the sanitized screencap, the recognized text, and the provenance identity of the capture. `Esc` closes the overlay without deleting the ledger event or touching the retained artifact.
- Kitty's graphics protocol displays the sanitized PNG directly in the overlay. Every other terminal receives a deterministic half-block cell raster, so the panel is never blank and never silently fails.
- `eyes1te verify` re-hashes every retained artifact and compares it to the digest recorded at acceptance. It reports intact, tampered, and missing artifacts and exits nonzero when the vault no longer matches the ledger.
- A fast Apple Vision recognition level, selected with `capture --fast` and used by the dashboard overlay where latency matters more than the last fraction of confidence.

### Fixed

- Restored the build on the current macOS toolchain. Rust 1.96 produced procedural-macro dylibs with a mis-aligned LINKEDIT string pool that macOS 27 refused to load, which surfaced as `E0463: can't find crate for 'thiserror_impl'` during `cargo check`, `cargo test`, and `cargo clippy`. The pinned toolchain moved to Rust 1.98.1 and the Cargo build override that worked around the defect was removed.
- Removed the duplicate `CoreMediaBridge` symbol collision between `screencapturekit` and `apple-cf`. The release build now links without linker warnings.
- Repaired the `eyes1te` command on the local PATH, which pointed at a removed Hermes Python virtual environment. `ops/install.sh` now publishes the canonical Rust release to `~/.local/opt/eyes1te` and links it into `~/.local/bin`.

### Changed

- `SCContentFilter::build()` now returns a result, and the capture path reports filter construction failures instead of propagating them into the linker.
- `ops/sync.sh` no longer refreshes the Omarchy mirror as part of the default push. The mirror lives on `intel-mac` over Tailscale SSH, needs interactive authentication, and its `~/mirrors` directory no longer exists on that host, so a GitHub push no longer depends on it. Mirror refresh is opt-in through `ops/sync.sh --mirror`, and a mirror failure can no longer fail an otherwise successful push.

## [1.0.0] - 2026-07-13

### Added

- Native macOS display capture through ScreenCaptureKit.
- Image signature, byte, pixel, and full-decode validation.
- Metadata-free PNG sanitization and dual SHA-256 provenance.
- Private optional artifact retention and strict JSONL event ledger.
- On-device Apple Vision OCR with non-persistent plaintext.
- Stable JSON CLI, doctor command, history command, and terminal dashboard.
- Canonical baseline, product, architecture, operations, security, and compatibility documentation.
- Pinned toolchain, current dependency majors, CI, Dependabot, and reproducible release script.

### Security

- Application directories are mode 0700 and local records/artifacts mode 0600.
- Imported source files are never copied by default.
- OCR is performed only after sanitization and OCR text is never written to the ledger.
