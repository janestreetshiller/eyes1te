# eyes1te

<p align="center">
  <img src="docs/assets/dashboard.svg" alt="eyes1te terminal dashboard" width="100%">
</p>

<p align="center">
  <img src="docs/assets/overlay.png" alt="eyes1te capture overlay: sanitized capture, recognized text, provenance" width="100%">
</p>

## System Abstract

eyes1te is a privacy-first inspection and provenance layer for macOS visual state. It captures or accepts an image, validates the actual payload, produces a metadata-free canonical representation, records SHA-256 provenance, and optionally performs on-device optical character recognition through Apple Vision. It is the canonical standalone implementation and requires no unfinished call, db3, or shared-policy projects.

The terminal surface uses a neutral identity: black ground, oxblood panels, bone ink, one red accent reserved for signal. Canonical source: `https://github.com/janestreetshiller/eyes1te`.

## Build and Verification Protocol

The reproducible release bundle is written to `build/`: the stripped native Mach-O binary, `SHA256SUMS`, and `BUILD-INFO.txt` (source, toolchain, target, and linkage evidence).

```bash
cargo build --release
# Note: Full testing/verification requires macOS environment with Xcode 26+ SDK.
```

## Architecture and System Design

<p align="center">
  <img src="docs/assets/pipeline.svg" alt="eyes1te validation and provenance pipeline" width="100%">
</p>

### Data handling guarantees

- Raw imported files are never copied into the vault.
- Every accepted image is checked by file signature, byte limit, pixel limit, and full decode.
- Sanitization means decoding pixels and re-encoding a metadata-free PNG.
- OCR runs locally through Apple Vision; plaintext is returned to the caller and not persisted.
- Retained captures and the append-only event ledger use private local permissions.
- JSON output and event schema v1 provide a stable automation surface.

### Implementation

The binary is a Rust CLI and terminal dashboard (ratatui on crossterm) with ScreenCaptureKit display capture (`screencapturekit` crate) and Apple Vision OCR (`objc2-vision`). Captures render through whichever image protocol the terminal actually supports — Kitty, Sixel, or iTerm2 — and every other terminal receives a deterministic half-block cell raster, so the panel is never blank. The terminal is queried directly for its capabilities rather than trusted from environment variables; `EYES1TE_ASCII=1` forces the plain raster path.

The dashboard surface presents outcomes, not mechanism: no filesystem paths, event identifiers, complete digests, or framework names on screen. A short fingerprint of the sanitized digest identifies a capture; everything else stays in the ledger and in `--json`, which are the automation surfaces. A failed capture states the corrective action rather than printing the error.

### Local data layout

```text
~/Library/Application Support/eyes1te/
├── artifacts/      # sanitized retained PNGs, mode 0700/0600
├── tmp/            # short-lived OCR/capture intermediates
└── events.jsonl    # append-only schema-v1 provenance records, mode 0600
```

Override with `--home <directory>` or `EYES1TE_HOME` for testing and isolated workflows.

## Prerequisites and Toolchain

- macOS 14 or newer; Apple Silicon or Intel.
- Rust 1.98.1 when building from source.
- Xcode 26+ SDK (full Xcode or matching Command Line Tools) when building from source.
- Screen Recording permission for the binary or the terminal that launches it.

## Build and Verification Protocol

```bash
./scripts/build-release.sh
./build/eyes1te doctor
```

The reproducible release bundle is written to `build/`: the stripped native Mach-O binary, `SHA256SUMS`, and `BUILD-INFO.txt` (source, toolchain, target, and linkage evidence).

```bash
./ops/ci.sh
```

`ops/ci.sh` runs format, check, test, clippy, release-build, and checksum verification locally on this machine. It does not require GitHub Actions, a hosted runner, or hosted minutes; GitHub Actions is disabled for this repository and its workflow file is historical. The optional local pre-push hook uses the same script: `git config core.hooksPath .githooks`.

## Interface and Specification

### Installation

```bash
./ops/install.sh
```

Copies the release binary to `~/.local/opt/eyes1te/eyes1te` and links it into `~/.local/bin`. The link points at the same inode, preserving the macOS Screen Recording identity that TCC grants per binary. Set `EYES1TE_PREFIX` to install elsewhere.

### Command surface

```bash
./build/eyes1te                                    # visual dashboard
./build/eyes1te doctor                             # readiness and display indexes
./build/eyes1te inspect ~/Desktop/input.png        # inspect without retaining pixels
./build/eyes1te inspect ~/Desktop/input.png --retain --ocr
./build/eyes1te windows                            # shareable window ids
./build/eyes1te capture --display 0                # sanitized result retained
./build/eyes1te capture --window 12345 --ocr       # one window, OCR returned
./build/eyes1te verify                             # re-hash vault against ledger
./build/eyes1te --json history --limit 20          # stable agent-facing output
```

`verify` re-hashes every retained artifact and compares it to the digest recorded at acceptance; it exits nonzero when the vault no longer matches the ledger.

### Dashboard controls

`c` captures display 0 and opens the capture overlay; `r` refreshes the ledger; `↑`/`↓` or `j`/`k` move through the ledger; `Enter` opens the selected observation; `?` shows the key sheet; `q` quits; `Esc` closes the overlay. The overlay shows the sanitized capture, the recognized text, and the provenance identity of the capture. Recognized text lives in the overlay only and is never written to the ledger.

## Documentation

- [Imported baseline](docs/BASELINE.md)
- [Final product definition](docs/PRODUCT.md)
- [Architecture and data boundaries](docs/ARCHITECTURE.md)
- [Operations and permissions](docs/OPERATIONS.md)
- [Compatibility and deprecation policy](docs/DEPRECATION_POLICY.md)
- [Security policy](SECURITY.md)
- [Roadmap](ROADMAP.md)

Current canonical release: **1.0.0**. See [STATUS.md](STATUS.md) and [CHANGELOG.md](CHANGELOG.md). The next scoped iteration keeps the terminal interface canonical and adds an explicit visual screencap overlay; see [ROADMAP.md](ROADMAP.md) for the bounded interaction, privacy, fallback, and screenshot-evidence requirements.
