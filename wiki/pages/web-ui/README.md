---
covers: [web/**]
reviewed: 2026-10-11
---
# Web UI

Svelte with CodeMirror (its merge view for conflicts), built by the flake's Node toolchain and served by the server;
planned (ADR-002).

## Release 0.1 scope (REQ-001 section 4)
Browse, compose, preview (the flattened template), status and diff, merge and resolve.

- A conflict resolved in the UI must show as resolved in the CLI (REQ-001 section 6).
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.
- **Rule (ADR-008):** uploads carry only managed files; a denylist (`.env`, `*.key`, ...) and secret detection block
  them.

Node arrives with the first web UI task (ADR-002).

See `../server/README.md`, `../security/README.md`.
