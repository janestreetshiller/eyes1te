# eyes1te Status

**Stage:** canonical v1.0.0

**Product:** functional native macOS terminal application

**Minimum OS:** macOS 14.0

**Event schema:** v1

**Canonical working copy:** `/Users/main/Documents/Documents - crw’s Mac mini/Workspace & Knowledge/Workspace/eyes1te`

## Verified on the target Mac

- Rust format, check, unit tests, and Clippy with warnings denied.
- Native arm64 linking against Vision, Foundation, and ScreenCaptureKit.
- `doctor` discovered the attached 2560×1440 display and confirmed private storage and Apple Vision readiness.
- Live 2560×1440 ScreenCaptureKit capture succeeded.
- Captured pixels passed all five validation/sanitization checks.
- Live OCR returned 16 observations at mean confidence 0.969; plaintext was not persisted.
- Stored directories are mode 0700 and stored records and artifacts are mode 0600.
- The installed `~/.local/bin/eyes1te` link resolves to the same inode as the release binary, so the Screen Recording grant carries over.

Runtime smoke-test artifacts were isolated under `/tmp` and deleted after verification.

## Canonical surfaces

- Native CLI and interactive Ratatui dashboard.
- Stable JSON for inspect, capture, history, and doctor workflows.
- Private JSONL event ledger and explicit sanitized artifact vault.
- Reproducible release under `build/` with checksum and build evidence.
- `ops/install.sh` publishes the release onto the local PATH.

## Conference promotion

- Promoted by an inode-preserving move on 2026-08-07; the former `Workspace/Developer/apps/eyes1te` source path is absent.
- The v1 terminal dashboard remains canonical.
- Upcoming scoped work is the terminal visual screencap overlay defined in `ROADMAP.md`; it must preserve the current explicit-capture and local-only privacy boundary.

## External integrations

`s0cial call`, db3, and a shared policy/provenance layer remain intentionally unimplemented because no stable local contracts were present at baseline. The standalone v1 JSON/event interfaces are the approved adapter boundary when those systems are ready.
