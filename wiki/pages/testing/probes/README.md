---
covers: [tests/**, crates/core/src/json/**, crates/cli/**, crates/server/**, crates/core/src/history/**, crates/core/src/apply/**, crates/project-fs/**]
reviewed: 2026-11-09
---
# Probes

Probe topics added from reviews of milestones 3 and 4. Older probe pages sit in `../` (see its README).

| Item | What it covers |
|---|---|
| `cli-binary-probes/` | Running `ctxm` in isolation: output, closed pipes, hostile names, commands that ask |
| `bom-probes.md` | Byte-order-mark shapes and matrix for the text merge types |
| `section-merge-probes.md` | Heading edits to probe in section-aligned merges (Markdown update and unapply restore) |
| `history/` | The history: hostile locks, the project files adapter, probing an update and `unapply` |
| `mutation-and-mode-probes/` | On-disk modes under umasks; mutation probes (no-op guard) and comparing review rounds in `mutation-and-mode-probes/mutations.md` |
| `json-probes.md` | Shapes to try on the JSON combine |
| `json-triple-probes/` | The random-triple probe for the JSON update and unapply, its source, amendment 1, layout sweep |
| `toml-triple-probes.md` | The random-triple probe for the TOML update, its source and findings |
| `server-probes.md` | Probing `ctxm serve` by hand: setup, starting and stopping it, curl flags, snapshots |
