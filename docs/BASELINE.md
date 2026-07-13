# Imported Baseline

## Finding

The imported `~/Desktop/eyes1te` directory was an **active skeleton**, not a working application.

Baseline preserved in Git commit `818bf0b` (`chore: preserve imported skeleton baseline`). No imported source was overwritten before this commit.

## Inventory at import

| Area | State |
|---|---|
| Repository | No `.git` directory, branches, remotes, or prior commits |
| Rust source | `src/main.rs` and `src/perception.rs` existed but were both zero bytes |
| Build | `cargo check --locked` failed with `E0601`: no `main` function |
| Documentation | README, STATUS, ROADMAP, and SECURITY described intended behavior |
| Dependencies | Capture, image, hashing, validation, TUI, and Vision crates were declared but unused |
| Launcher | Documentation claimed `s0cial call` registration; no `s0cial` executable was present on this Mac |
| GitHub | No remote; authenticated `janestreetshiller` account was available |

## Recovered intent

The imported documents consistently identified these planned capabilities:

1. Trustworthy macOS screen capture with explicit permission errors.
2. Raw and sanitized SHA-256 hashes.
3. Validation reports for every accepted perception event.
4. Concise machine-readable output for agents.
5. A safe ignored local artifact directory.
6. Tests around provenance and validation.
7. Apple Vision OCR without moving the Rust core into Xcode.
8. Future integration with `s0cial call`, shared policy/provenance, and db3.

## Decisions made during canonicalization

- The product must work independently before external ecosystem integrations.
- Sanitization has a concrete meaning: full decode followed by metadata-free PNG encoding.
- OCR plaintext is transient; only counts, confidence, and a text hash enter the ledger.
- The event format is explicitly versioned (`schema_version: 1`).
- Current stable dependencies were adopted before v1.0 instead of preserving unused stale majors.
- macOS 14 is the minimum because the chosen single-frame ScreenCaptureKit API begins there.

## Research evidence

- Apple: [Capturing screen content in macOS](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos)
- Apple: [Recognizing text in images](https://developer.apple.com/documentation/vision/recognizing-text-in-images)
- Rust ScreenCaptureKit bindings: [screencapturekit](https://doom-fish.github.io/screencapturekit-rs/screencapturekit/)

Apple documents that Screen Recording permission is requested on first capture and that the application must be restarted after permission is granted. The operational guide reflects that exact behavior.
