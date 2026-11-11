# Architecture

## Pipeline

```text
source image / ScreenCaptureKit
             │
             ▼
  byte limit + magic number
             │
             ▼
 header dimensions + pixel limit
             │
             ▼
       complete decode
             │
             ▼
 metadata-free PNG re-encode
      ┌──────┴────────┐
      ▼               ▼
 SHA-256 record   Apple Vision OCR
      │               │
      │         transient plaintext
      │         summary + text hash
      └──────┬────────┘
             ▼
 private JSONL ledger
             │
     optional retained PNG
```

See the [visual pipeline](assets/pipeline.svg).

## Modules

| Module | Responsibility |
|---|---|
| `capture` | ScreenCaptureKit display/window enumeration and one-shot PNG capture |
| `perception` | Limits, type detection, decode, sanitization, hashing, orchestration |
| `ocr` | Apple Vision text recognition against sanitized pixels |
| `model` | Stable schema-v1 event and doctor structures |
| `paths` | Private application-support paths and permissions |
| `store` | Strict append/read of the JSONL ledger; corruption is surfaced, never skipped |
| `thumbnail` | Deterministic half-block cell raster for terminals without a graphics protocol |
| `graphics` | Kitty graphics protocol transport for terminals that can display images |
| `verify` | Re-hashes retained artifacts and compares them to their ledger records |
| `tui` | Canonical visual dashboard, capture overlay, and direct capture action |
| `main` | CLI, JSON/human rendering, and readiness checks |

## Data boundary

Raw imports remain at their original location and are only read. Screen captures begin as short-lived files under the private `tmp/` directory. All accepted pixels are decoded and re-encoded before retention or OCR.

The ledger contains local source descriptors and hashes, so it is sensitive even though it excludes raw pixels and OCR plaintext. It is created mode `0600`; app directories are mode `0700`.

## Event schema v1

Every accepted event includes:

- UUID and UTC timestamp;
- event kind (`inspect` or `capture`);
- source descriptor, MIME type, byte length, and dimensions;
- source and sanitized SHA-256 hashes;
- optional sanitized artifact path;
- each successful validation check;
- warnings such as extension/signature mismatch;
- optional OCR line/character counts, confidence, and plaintext hash.

Schema fields are additive within v1. Breaking meaning or removing fields requires schema v2 and a migration note.

## Platform linkage

The binary links Apple Vision, Foundation, and ScreenCaptureKit. `build.rs` discovers the Swift compatibility archive location used by either standalone Command Line Tools or full Xcode. The deployment target is explicitly macOS 14.0.
