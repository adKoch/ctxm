# no-interpolating-doc-edits
Proposed by: inspector, task `REQ-010-3I-library-status-cli` (inspection r1, 2026-11-27).

Proposed: workers do text edits to docs with the edit tool or a script that does not interpolate, not with Perl double-quoted substitutions, because `@<digit>` and `$<name>` vanish without notice (3I lost `@2` from `coding@2.1-b` in `docs/cli.md` this way). A note in the agents' working rules (a template part).
