# Canonical Product Definition

## Product goal

eyes1te is the local **visual evidence intake boundary** for a person or agent on macOS. Its job is to convert untrusted visual input into a validated, inspectable, provenance-bearing event before another tool reasons about or acts on that input.

## Canonical v1 user outcomes

A user can:

- launch a legible terminal dashboard;
- discover capture readiness and display indexes;
- capture a complete display through ScreenCaptureKit;
- list shareable windows and capture one window by ScreenCaptureKit id;
- inspect PNG, JPEG, GIF, TIFF, BMP, WebP, and AVIF images;
- reject unknown, oversized, over-dimensioned, or undecodable payloads;
- compare the original SHA-256 with the sanitized-pixel SHA-256;
- retain a private metadata-free PNG by explicit choice;
- run accurate on-device OCR without persisting recognized plaintext;
- consume stable pretty JSON from every non-interactive workflow;
- review an append-only local ledger.

## Non-goals for v1

- Continuous video or audio recording.
- Background surveillance or automatic periodic capture.
- Uploading pixels or OCR text to any service.
- Editing source files.
- Pretending external `s0cial call`, db3, or policy contracts exist before those projects publish stable interfaces.
- A notarized GUI application bundle. v1 is a native terminal application and CLI binary.

## Acceptance criteria

| Criterion | Evidence |
|---|---|
| Buildable | Pinned Rust toolchain, lockfile, release script, CI |
| Functional | Live ScreenCaptureKit capture and Apple Vision OCR exercised on the target Mac |
| Safe defaults | Imports are not retained; OCR plaintext is not persisted |
| Agent-ready | `--json`, explicit schema version, deterministic commands |
| Visually usable | Ratatui dashboard plus canonical SVG reference |
| Auditable | Baseline commit, architecture, security, changelog, checksum |
| Deprecation-resistant | Current major dependencies, monthly update checks, locked release build |

## Product boundary

The v1 binary is canonical. Ecosystem adapters may call it, parse its JSON, or ingest event summaries, but they must not duplicate its capture, validation, sanitization, or OCR rules.
