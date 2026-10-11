# Matching and usage (batch after milestone 1, 2026-10-12)

- Always read (TSK-001..004, every agent): core/formats/README.md, core/library/templates.md,
  development/golden-vectors.md; format work also its format page; development/rust-workspace.md for crate tasks.
- Used without being assigned: core/formats/text-and-whole-file.md, core/history/update-and-unapply.md (merge
  semantics), testing/golden-vectors.md. Assign them to handler tasks.
- Assigned but not read: none seen. Not read lately: architecture/modes.md, ports-and-adapters.md, security,
  e2e.md, tiers.md (except TSK-001), glossary.
- Agents write `Wiki: missing` for edge cases; check for them in Logs of handler tasks. Handler tasks should get
  core/formats/handler-pitfalls.md as a must-read.
- Wiki lines in pages run past 120 characters when edited by hand: run `awk 'length>120'` on touched pages.
- Pages edited by many tasks (markdown.md, toml.md) stay near 440 words; plan a split before 570.

# References batch for TSK-009/010 (2026-10-11)
- Task scopes that include `wiki/pages/**` write new pages: put the nearest existing page (joining.md, templates.md)
  first in Must read. Vector-harness tasks: development/golden-vectors.md first, handler-pitfalls.md for byte cases.
- `Wiki: missing` lines stay in the finished task's Log (records are not mine to edit); the note is the thing removed.
