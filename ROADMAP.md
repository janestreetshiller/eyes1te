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

## Completed — terminal visual screencap overlay

The terminal interface remains the canonical product surface. The overlay was added to that interface rather than creating a second web or desktop frontend.

- [x] `c` captures only after the existing explicit user action and opens a modal overlay in the Ratatui dashboard.
- [x] The overlay renders the sanitized screencap as a terminal-native thumbnail when a supported graphics protocol is available, with a deterministic cell-raster fallback.
- [x] The same overlay shows display identity, capture time, pixel dimensions, source and sanitized SHA-256 identities, retention state, and OCR observation count without persisting OCR plaintext.
- [x] `Esc` closes the overlay without deleting the ledger event; retention remains governed by the existing explicit `--retain` boundary.
- [x] Unsupported terminals receive the deterministic fallback, never a blank panel or a silent failure.
- [x] Acceptance requires a screenshot of the running terminal dashboard with the overlay visibly open, plus the existing format, test, Clippy, release, checksum, and `doctor` gates.

The overlay also shows the recognized text itself, held in memory for the life of the overlay and never written to the ledger. The capture is drawn through Kitty's graphics protocol, Sixel, or the iTerm2 inline image protocol, whichever the terminal actually supports, and through the half-block cell raster everywhere else.

## Completed — the Ouros surface

The dashboard was rebuilt on the Ouros identity rather than left as a generic dark panel.

- [x] The palette is the official Ouros theme kit, so eyes1te reads as part of the same family as the Ouros terminal, bar, and website. The accent is reserved for signal.
- [x] The wordmark is drawn in half blocks from a visible pixel bitmap, so it survives every terminal and can be reviewed in source.
- [x] The ledger is selectable. `↑`/`↓` and `j`/`k` move through it, and `Enter` opens a retained observation without capturing a new one.
- [x] The surface shows outcomes and never mechanism. A dedicated projection layer builds every visible value, so a path, an identifier, a complete digest, or a raw error chain has nowhere to reach the screen.
- [x] The terminal is asked what it can do, through the cell-size query and the device identity query, rather than trusted to describe itself through environment variables.
- [x] `EYES1TE_ASCII=1` forces the plain raster path.

Background capture, hidden polling, cloud OCR, automatic upload, and a duplicate GUI implementation remain out of scope.

## Completed — artifact verification

- [x] `eyes1te verify` re-hashes every retained artifact and compares it to the digest recorded at acceptance.
- [x] The command reports intact, tampered, and missing artifacts, and exits nonzero when the vault does not match the ledger.

Background capture, hidden polling, cloud OCR, automatic upload, and a duplicate GUI implementation remain out of scope.

## Reasonable future product work

- [x] Window listing and one-shot window capture through ScreenCaptureKit.
- [ ] Window and region selection through Apple's native content picker.
- [ ] User-defined retention windows with dry-run and explicit confirmation.
- [ ] Signed and notarized `.app` wrapper while retaining the Rust core and CLI.
- [ ] Universal macOS release assembly from separately verified arm64 and x86_64 builds.
- [ ] Event-ledger integrity chaining if the threat model expands beyond accidental corruption.

## Excluded

Background surveillance, hidden periodic capture, cloud OCR, and implicit artifact upload are outside the product goal.
