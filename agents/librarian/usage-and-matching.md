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

# References batch for TSK-011/012 (2026-10-11)
- Closest model for adapter and render tasks is core/library/template-toml.md (port as built, flatten result with
  `render`/variables); ports-and-adapters.md for adapter tasks.
- Reviewer notes on path probes now live in testing/library-path-probes.md; assign it to tasks reading paths.
- Tasks renamed by the Leader (join by copy: TSK-012 -> TSK-022): grep `wiki/` for stale task numbers each batch.
- Do not `git add agents` blindly: other agents leave untracked notes there.

# References batch for TSK-023 (2026-10-11)
- Reviewer probe notes (minijinja, line endings, unreadable content) now live in core/rendering/README.md and
  testing/probe-matrices.md; assign probe-matrices.md to handler and rendering review tasks.
- References for TSK-024 (2026-10-11): closest model is handler-pitfalls.md (TSK-006 edit plan); markdown.md is at the word limit, so TSK-024 may split it.
