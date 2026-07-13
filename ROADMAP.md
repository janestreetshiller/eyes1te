# eyes1te Roadmap

## Completed — Canonical v1

- [x] Explicit ScreenCaptureKit permission diagnostics and display discovery.
- [x] One-shot native display capture.
- [x] Raw and sanitized SHA-256 hashes.
- [x] Signature, byte, pixel, full-decode, and metadata-strip checks.
- [x] Private application-support directory and optional artifact retention.
- [x] Stable machine-readable JSON and schema-v1 event ledger.
- [x] On-device Apple Vision OCR with non-persistent plaintext.
- [x] Tests, strict Clippy, pinned toolchain, locked dependencies, and release packaging.
- [x] Canonical terminal dashboard and visual documentation.

## Next — Ecosystem adapters

These items were present in the imported plan but are blocked on external contracts, not missing core behavior:

- [ ] Register the released binary with `s0cial call` and hotkey `e` after the launcher exists on the target Mac and publishes a versioned registration format.
- [ ] Export schema-v1 event summaries to the shared policy/provenance layer after its event contract is stable.
- [ ] Add an opt-in db3 sink after retention, redaction, and migration behavior are defined.

Adapters must call the canonical eyes1te binary/library. They must not fork capture or validation logic.

## Reasonable future product work

- [ ] Window and region selection through Apple's native content picker.
- [ ] User-defined retention windows with dry-run and explicit confirmation.
- [ ] Signed and notarized `.app` wrapper while retaining the Rust core and CLI.
- [ ] Universal macOS release assembly from separately verified arm64 and x86_64 builds.
- [ ] Event-ledger integrity chaining if the threat model expands beyond accidental corruption.

## Excluded

Background surveillance, hidden periodic capture, cloud OCR, and implicit artifact upload are outside the product goal.
