# Security Policy

## Sensitive material

eyes1te can see screens, local images, document content, and OCR text. Treat the artifact vault and event ledger as sensitive local data.

Never commit screenshots, OCR dumps, local document extracts, `.env` files, application-support state, or perception events containing private source descriptors.

## Implemented controls

- Inputs are read-only and never overwritten.
- Files over 128 MiB are rejected before allocation.
- Images over 100 million pixels are rejected before full decode.
- Magic-number MIME detection is authoritative; extension mismatch becomes a warning.
- OCR only receives fully decoded, metadata-free PNG pixels.
- Imported pixels are not retained without `--retain`.
- Screen captures are explicit user actions and retained in the private vault.
- OCR plaintext is returned to the active caller and excluded from the ledger.
- SHA-256 hashes identify both source bytes and canonical sanitized bytes.
- Local directories use mode 0700; files use mode 0600.
- Ledger corruption is surfaced with a record number instead of silently ignored.
- There are no network dependencies or upload paths in the application.

## Permission behavior

Screen capture relies on macOS Screen & System Audio Recording privacy controls. eyes1te reports permission failure and instructs the user to grant access and restart. It never attempts to bypass TCC.

## Known boundaries

- A process that can read the user's account can potentially read eyes1te local data.
- SHA-256 provenance proves byte identity, not who originally created an image.
- The JSONL ledger detects malformed records, not malicious deletion or valid-record rewriting.
- Ad-hoc local code signing is not Apple notarization.

## Reporting

Because this is a private repository, report vulnerabilities through a private GitHub security advisory or directly to the repository owner. Do not place private captured content in an issue.
