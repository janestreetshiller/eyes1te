# eyes1te Status

**Stage:** canonical v1.1.0

**Product:** functional native macOS terminal application

**Minimum OS:** macOS 14.0

**Event schema:** v1

**Canonical working copy:** `/Users/main/Code/tools/eyes1te`

## Verified on the target Mac

- Rust format, check, unit tests, and Clippy with warnings denied.
- Native arm64 linking against Vision, Foundation, and ScreenCaptureKit.
- `doctor` discovered the attached 2560×1440 display and confirmed private storage and Apple Vision readiness.
- Live 2560×1440 ScreenCaptureKit capture succeeded.
- Captured pixels passed all five validation/sanitization checks.
- Live OCR returned 176 observations at the fast recognition level; plaintext was not persisted.
- The dashboard capture overlay was observed open in Kitty, showing the sanitized capture through the terminal graphics protocol, the recognized text, and the provenance identity. The overlay closed without leaving a residual image.
- The half-block cell raster fallback was observed in a terminal without a graphics protocol.
- `verify` reported every retained artifact intact, and detected a single altered byte in an artifact as `tampered` with a nonzero exit, before the artifact was restored.
- Stored directories are mode 0700 and stored records and artifacts are mode 0600.
- The installed `~/.local/bin/eyes1te` link resolves to the same inode as the release binary, so the Screen Recording grant carries over.

Runtime smoke-test artifacts were isolated under `/tmp` and deleted after verification.

## Canonical surfaces

- Native CLI and interactive Ratatui dashboard, rebuilt on the Ouros identity with a half-block wordmark, metric tiles, a selectable ledger, and a keycap footer.
- Capture overlay with the sanitized image, the recognized text, and the provenance identity, drawn through Kitty, Sixel, or iTerm2 graphics, and through a deterministic half-block raster everywhere else.
- A surface that shows outcomes and never mechanism: no paths, no identifiers, no complete digests, no framework names, no raw error chains.
- Stable JSON for inspect, capture, history, verify, and doctor workflows.
- Private JSONL event ledger and explicit sanitized artifact vault.
- `eyes1te verify` proves the vault still matches the ledger.
- Reproducible release under `build/` with checksum and build evidence.
- `ops/install.sh` publishes the release onto the local PATH.

## Conference promotion

- Promoted by an inode-preserving move on 2026-08-07; the former `Workspace/Developer/apps/eyes1te` source path is absent.
- The v1 terminal dashboard remains canonical.
- Upcoming scoped work is the terminal visual screencap overlay defined in `ROADMAP.md`; it must preserve the current explicit-capture and local-only privacy boundary.

## External integrations

`s0cial call`, db3, and a shared policy/provenance layer remain intentionally unimplemented because no stable local contracts were present at baseline. The standalone v1 JSON/event interfaces are the approved adapter boundary when those systems are ready.
