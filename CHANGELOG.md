# Changelog

All notable changes are documented here. The format follows Keep a Changelog principles.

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
