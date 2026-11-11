# Changelog

All notable changes are documented here. The format follows Keep a Changelog principles.

## [Unreleased]

### Added

- `eyes1te windows` lists shareable layer-0 windows with ScreenCaptureKit ids, pid, application, and frame.
- `eyes1te capture --window <id>` captures one window through ScreenCaptureKit, then runs the same sanitize/hash/OCR pipeline as display capture.
- OCR JSON now includes normalized Vision bounding boxes on each line so a host can map text without a second recognizer.

- The terminal surface was rebuilt on the Ouros identity: a half-block `EYES1TE` wordmark, a status strip, three metric tiles with a live activity meter, a selectable perception ledger, and a keycap footer. The palette is the official Ouros theme kit, so eyes1te now reads as part of the same family as the Ouros terminal, bar, and website.
- Wide terminal graphics acceptance. A capture is shown through the Kitty graphics protocol, Sixel, or the iTerm2 inline image protocol, whichever the terminal actually supports, and every other terminal receives the deterministic half-block raster. Kitty is preferred because it can place a picture over the cells beneath it and resize it without another upload.
- The terminal now asks the terminal itself what it can do: `CSI 16 t` for the cell size in pixels and `CSI c` for the terminal's own capability list, which is how Sixel support is found in terminals that do not name it in their environment.
- `EYES1TE_ASCII=1` forces the plain raster path, for terminals and for anyone who does not want escape sequences on the wire.
- A capture overlay in the terminal dashboard. `c` captures display 0 and opens a modal that shows the sanitized screencap, the recognized text, and the provenance identity of the capture. `Esc` closes the overlay without deleting the ledger event or touching the retained artifact.
- `eyes1te verify` re-hashes every retained artifact and compares it to the digest recorded at acceptance. It reports intact, tampered, and missing artifacts and exits nonzero when the vault no longer matches the ledger.
- A fast Apple Vision recognition level, selected with `capture --fast` and used by the dashboard overlay where latency matters more than the last fraction of confidence.

### Changed

- The terminal no longer prints internals. Filesystem paths, event identifiers, complete digests, framework names, and raw error chains are gone from the surface; a dedicated projection layer builds every visible value, so the guarantee is structural rather than a matter of remembering. The ledger and `--json` still carry every internal, unchanged, for automation.
- A failed capture now says what to do about it instead of printing the error. A missing screen recording permission reads as "Screen recording is not available" with the remedy beside it.
- The dashboard is now selectable. `↑`/`↓` or `j`/`k` move through the ledger and `Enter` opens the selected observation, so a retained capture can be reopened without capturing a new one.
- `ops/install.sh` publishes the release. The link keeps resolving to the same inode, so the macOS Screen Recording grant carries over.

### Fixed

- Restored the build on the current macOS toolchain. Rust 1.96 produced procedural-macro dylibs with a mis-aligned LINKEDIT string pool that macOS 27 refused to load, which surfaced as `E0463: can't find crate for 'thiserror_impl'` during `cargo check`, `cargo test`, and `cargo clippy`. The pinned toolchain moved to Rust 1.98.1 and the Cargo build override that worked around the defect was removed.
- Removed the duplicate `CoreMediaBridge` symbol collision between `screencapturekit` and `apple-cf`. The release build now links without linker warnings.
- Repaired the `eyes1te` command on the local PATH, which pointed at a removed Hermes Python virtual environment. `ops/install.sh` now publishes the canonical Rust release to `~/.local/opt/eyes1te` and links it into `~/.local/bin`.
- `SCContentFilter::build()` now returns a result, and the capture path reports filter construction failures instead of propagating them into the linker.
- `ops/sync.sh` no longer refreshes the Omarchy mirror as part of the default push. The mirror lives on `intel-mac` over Tailscale SSH, needs interactive authentication, and its `~/mirrors` directory no longer exists on that host, so a GitHub push no longer depends on it. Mirror refresh is opt-in through `ops/sync.sh --mirror`, and a mirror failure can no longer fail an otherwise successful push.

### Security

- Recovered a standalone `deny.toml` supply-chain policy for Apple silicon:
  no advisory exceptions, an explicit license allowlist, no unknown Git or
  registry sources, no wildcard dependencies, and no `ring`. Run
  `cargo deny check` with an installed cargo-deny tool for policy acceptance;
  recovery does not claim a policy pass or alter the functional capture/OCR
  implementation or canonical CI.

- The terminal surface carries no filesystem path, no event identifier, and no complete digest. Only a short fingerprint of the sanitized digest is shown, which is enough to recognise a picture from its neighbours.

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
