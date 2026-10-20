# Compatibility and Deprecation Policy

The project cannot guarantee that Apple, crates.io authors, or GitHub will never deprecate an API. It does guarantee that deprecation will be detected deliberately instead of entering the canonical branch accidentally.

## Controls

1. **Exact compiler:** `rust-toolchain.toml` pins Rust 1.98.1.
2. **Locked dependencies:** release and CI builds use committed `Cargo.lock`.
3. **Current v1 foundation:** v1 was implemented against ScreenCaptureKit 11, objc2 0.6, objc2 framework crates 0.3, dirs 6, and infer 0.19 rather than the unused imported majors.
4. **Warnings fail CI:** Clippy runs with `-D warnings` on macOS.
5. **Tests:** validation, mismatch reporting, rejection, and provenance behavior are exercised without capture permissions.
6. **Live doctor:** Apple Vision and ScreenCaptureKit are checked on the actual target Mac.
7. **Monthly dependency review:** Dependabot proposes Cargo and GitHub Actions updates; nothing merges automatically.
8. **Immutable schema meaning:** breaking event changes require a new schema version.
9. **Baseline history:** the imported skeleton and every canonical stage remain recoverable in Git.
10. **Reproducible output:** the build script emits source/toolchain metadata and SHA-256 evidence.
11. **Host-tool isolation:** release runtime code and procedural macros both stay optimized. Rust 1.96 emitted procedural-macro dylibs that macOS 27 refused to load, so the Cargo build override unstripped them; Rust 1.98.1 fixed that loader defect upstream and the override was removed. The final Mach-O is stripped separately.
12. **SDK separation:** ScreenCaptureKit 11's `apple-metal` bridge compiles Metal symbols introduced in macOS 26, so CI uses Xcode 26 on `macos-26`; `MACOSX_DEPLOYMENT_TARGET=14.0` preserves the declared runtime minimum for the APIs eyes1te calls.

## Upgrade rule

A dependency or toolchain update is accepted only after format, check, tests, Clippy, release build, `doctor`, and a real capture/OCR smoke test pass. Major upgrades also require review of upstream migration notes and this document.

## Supported platform

- Canonical minimum: macOS 14.0
- Canonical architectures: `aarch64-apple-darwin` and `x86_64-apple-darwin`
- Locally produced binary: target host architecture, identified in `BUILD-INFO.txt`

Older macOS releases are intentionally unsupported because single-frame `SCScreenshotManager` begins at macOS 14.
