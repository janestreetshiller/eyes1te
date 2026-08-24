# eyes1te Status

**Stage:** canonical v1.0.0

**Product:** functional native macOS terminal application

**Minimum OS:** macOS 14.0

**Event schema:** v1

**Canonical conference root:** `/Users/main/August Workspace/eyes1te`

## Verified on the target Mac

- Rust format, check, unit tests, and Clippy with warnings denied.
- Native arm64 linking against Vision, Foundation, and ScreenCaptureKit.
- `doctor` discovered two displays and confirmed private storage and Apple Vision readiness.
- Live 2560×1440 ScreenCaptureKit capture succeeded.
- Captured pixels passed all five validation/sanitization checks.
- Live OCR returned 92 observations at mean confidence 0.952; plaintext was not persisted.

Runtime smoke-test artifacts were isolated under `/tmp` and deleted after verification.

## Canonical surfaces

- Native CLI and interactive Ratatui dashboard.
- Stable JSON for inspect, capture, history, and doctor workflows.
- Private JSONL event ledger and explicit sanitized artifact vault.
- Reproducible release under `build/` with checksum and build evidence.

## Conference promotion

- Promoted by an inode-preserving move on 2026-08-07; the former `Workspace/Developer/apps/eyes1te` source path is absent.
- The v1 terminal dashboard remains canonical.
- Upcoming scoped work is the terminal visual screencap overlay defined in `ROADMAP.md`; it must preserve the current explicit-capture and local-only privacy boundary.

## External integrations

`s0cial call`, db3, and a shared policy/provenance layer remain intentionally unimplemented because no stable local contracts were present at baseline. The standalone v1 JSON/event interfaces are the approved adapter boundary when those systems are ready.
