# Operations

## Local gate

`ops/ci.sh` runs the same steps as the continuous integration workflow: format, check, test, Clippy, the release build, and the checksum verification. The pre-push hook runs that script, so a failing gate is caught locally instead of after the push.

```bash
ops/ci.sh
```

Install the hook once per clone:

```bash
git config core.hooksPath .githooks
```

## Continuous integration

The workflow runs on a self-hosted runner on the development Mac. The GitHub-hosted macOS arm64 pool is frequently saturated, which leaves jobs queued instead of running, and the gates need a real Mac for ScreenCaptureKit, Apple Vision, and the native release build.

The runner is registered as `metal-mini-eyes1te` with the labels `self-hosted`, `macOS`, `ARM64`, and `eyes1te`. It runs as the launchd agent `com.github.actions.runner.eyes1te`, so it comes back after a restart.

```bash
launchctl list | grep actions.runner
gh api repos/janestreetshiller/eyes1te/actions/runners --jq '.runners[].status'
```

## First run

1. Build with `./scripts/build-release.sh`.
2. Run `./build/eyes1te doctor`.
3. If ScreenCaptureKit reports a permission failure, open **System Settings → Privacy & Security → Screen & System Audio Recording**.
4. Enable the terminal or application used to launch eyes1te.
5. Fully quit and restart that application, then rerun `doctor`.
6. Run `./ops/install.sh` to publish the release onto the local PATH as `eyes1te`.

Apple requires restart after first permission grant. eyes1te does not attempt to bypass this control.

## Capture

```bash
./build/eyes1te doctor                 # lists display indexes
./build/eyes1te capture --display 0
./build/eyes1te capture --display 1 --ocr
./build/eyes1te windows --app "Ouros X"
./build/eyes1te capture --window 12345 --ocr
```

Captures are always retained as sanitized PNGs because capture is an explicit artifact-producing action. OCR plaintext is printed to the invoking process but excluded from `events.jsonl`.

## Inspect

```bash
./build/eyes1te inspect image.jpg
./build/eyes1te inspect image.jpg --retain
./build/eyes1te --json inspect image.jpg --ocr
```

Imported images are not retained unless `--retain` is present. Validation occurs before OCR.

## Automation contract

- Put `--json` before or after the subcommand; it is global.
- Treat nonzero exit status as failure.
- Check `schema_version` before consuming event fields.
- Do not scrape human output.
- Do not assume an artifact exists for `inspect`; check `artifact_path`.

## Recovery

- Ledger parse failure is treated as corruption and reported with the record number.
- The application never silently skips malformed ledger entries.
- Back up `~/Library/Application Support/eyes1te/` if event history matters.
- Deleting an artifact does not alter its historical hash record.

## Release verification

```bash
cd build
shasum -a 256 -c SHA256SUMS
./eyes1te --version
./eyes1te doctor
```
