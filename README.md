<p align="center">
  <img src="docs/assets/dashboard.svg" alt="eyes1te canonical terminal dashboard" width="100%">
</p>

<p align="center">
  <img src="docs/assets/overlay.png" alt="eyes1te capture overlay showing the sanitized screencap, recognized text, and provenance" width="100%">
</p>
# eyes1te

**Canonical source:** `janestreetshiller/eyes1te` (private)  
**Working copy:** `/Users/main/Code/tools/eyes1te`  
**Promoted:** 2026-08-07.

**Look first. Touch second.** eyes1te is a privacy-first macOS inspection layer that captures or accepts an image, validates its real payload, creates a metadata-free canonical representation, records SHA-256 provenance, and optionally performs on-device Apple Vision OCR.

The repository is the canonical standalone implementation. It does not require the unfinished `s0cial call`, db3, or shared-policy projects to work.

The terminal surface carries the Ouros identity: black ground, oxblood panels, bone ink, and one red accent. The accent is reserved for signal, and nothing else is red.

## Trust contract

- Raw imported files are never copied into the vault.
- Every accepted image is checked by file signature, byte limit, pixel limit, and full decode.
- Sanitization means decoding pixels and re-encoding a metadata-free PNG.
- OCR runs locally through Apple Vision; plaintext is returned to the caller and **not persisted**.
- Retained captures and the append-only event ledger use private local permissions.
- JSON output and event schema v1 provide a stable automation surface.

<p align="center">
  <img src="docs/assets/pipeline.svg" alt="eyes1te validation and provenance pipeline" width="100%">
</p>

## Requirements

- macOS 14 or newer
- Apple Silicon or Intel Mac
- Rust 1.98.1 only when building from source
- Xcode 26+ SDK (full Xcode or matching Command Line Tools) when building from source
- Screen Recording permission for the binary or the terminal that launches it

## Build

```bash
./scripts/build-release.sh
./build/eyes1te doctor
```

The reproducible release bundle is written to `build/`:

- `eyes1te` — stripped native Mach-O binary
- `SHA256SUMS` — release checksum
- `BUILD-INFO.txt` — source, toolchain, target, and linkage evidence

## Verify

```bash
./ops/ci.sh
```

`ops/ci.sh` runs format, check, test, clippy, release-build, and checksum verification directly on this Mac. It does not require GitHub Actions, a GitHub runner, or hosted minutes. GitHub Actions is disabled for this repository; the workflow file is historical, not a prerequisite for local work. The optional local pre-push hook uses this same script: `git config core.hooksPath .githooks`.

## Install

```bash
./ops/install.sh
```

This copies the release binary to `~/.local/opt/eyes1te/eyes1te` and links it into `~/.local/bin`, so `eyes1te` resolves on the PATH. The link points at the same inode, which keeps the macOS Screen Recording identity that TCC grants per binary. Set `EYES1TE_PREFIX` to install somewhere else.

## Use

```bash
# Open the visual dashboard
./build/eyes1te

# Readiness and display indexes
./build/eyes1te doctor

# Inspect without retaining image pixels
./build/eyes1te inspect ~/Desktop/input.png

# Retain only the sanitized PNG and run private OCR
./build/eyes1te inspect ~/Desktop/input.png --retain --ocr

# Capture the first display; the sanitized result is retained
./build/eyes1te capture --display 0

# Prove the vault still matches the provenance ledger
./build/eyes1te verify

# Stable agent-facing output
./build/eyes1te --json history --limit 20
```

In the dashboard: `c` captures display 0 and opens the capture overlay, `r` refreshes the ledger, `↑`/`↓` or `j`/`k` move through the ledger, `Enter` opens the selected observation, `?` shows the key sheet, `q` quits, and `Esc` closes the overlay. The overlay shows the sanitized capture, the recognized text, and the provenance identity of the capture. Recognized text lives in the overlay only and is never written to the ledger.

The capture is drawn with whichever image protocol the terminal actually supports — Kitty, Sixel, or iTerm2 — and every other terminal gets a deterministic half-block cell raster, so the panel is never blank. The terminal is asked directly what it can do rather than trusted to describe itself through environment variables. `EYES1TE_ASCII=1` forces the plain raster path.

The surface shows outcomes, never mechanism. There are no filesystem paths, no event identifiers, no complete digests, and no framework names on screen; a short fingerprint of the sanitized digest is enough to recognise a capture, and everything else stays in the ledger and in `--json`, which are the automation surfaces. A failed capture says what to do about it instead of printing the error.

`verify` re-hashes every retained artifact and compares it to the digest recorded when it was accepted. It exits nonzero when the vault no longer matches the ledger.

## Private data

By default, local state is stored under:

```text
~/Library/Application Support/eyes1te/
├── artifacts/      # sanitized retained PNGs, mode 0700/0600
├── tmp/            # short-lived OCR/capture intermediates
└── events.jsonl    # append-only schema-v1 provenance records, mode 0600
```

Override it with `--home <directory>` or `EYES1TE_HOME` for testing and isolated workflows.

## Canonical documentation

- [Imported baseline](docs/BASELINE.md)
- [Final product definition](docs/PRODUCT.md)
- [Architecture and data boundaries](docs/ARCHITECTURE.md)
- [Operations and permissions](docs/OPERATIONS.md)
- [Compatibility and deprecation policy](docs/DEPRECATION_POLICY.md)
- [Security policy](SECURITY.md)
- [Roadmap](ROADMAP.md)

Current canonical release: **1.0.0**. See [STATUS.md](STATUS.md) and [CHANGELOG.md](CHANGELOG.md).

The next scoped conference iteration keeps the terminal interface canonical and adds an explicit visual screencap overlay. See [ROADMAP.md](ROADMAP.md) for the bounded interaction, privacy, fallback, and screenshot-evidence requirements.
