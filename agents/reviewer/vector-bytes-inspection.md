# Inspecting golden vector bytes (BOM, CRLF)

- The host has no `python3`; use `od -c <file> | head` to see a BOM (`357 273 277`) or `\r` in vector files.
- `scripts/check.sh` in a task worktree finishes in about a minute; its summary is the last lines (`build ok` …).
