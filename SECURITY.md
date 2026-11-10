# eyes1te Security

## Sensitive Material

eyes1te may see the screen, local files, document content, and OCR text. Treat
all captured artifacts as sensitive by default.

Do not commit:

- Screenshots
- OCR dumps
- Local document extracts
- Perception event payloads containing private content
- `.env` files or local permission/config state

## Rules

- Validate inputs before OCR or downstream use.
- Keep hashes/provenance separate from raw private content where possible.
- Store raw captures only in ignored local artifact directories.
- Make permission failures explicit and non-destructive.

