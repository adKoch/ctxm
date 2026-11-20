---
covers: [tests/**, crates/core/src/json/**, crates/cli/**, crates/server/**, crates/core/src/history/**, crates/core/src/apply/**, crates/project-fs/**]
reviewed: 2026-11-09
---
# Probes

Probe topics added from reviews of milestones 3 and 4. Older probe pages sit in `../` (see its README).

| Item | What it covers |
|---|---|
| `cli-binary-probes/` | Running `ctxm` in isolation: output, closed pipes, hostile names, commands that ask |
| `history/` | The history: hostile locks, the project files adapter, probing an update and `unapply` |
| `mutation-and-mode-probes/` | On-disk modes under umasks; mutation probes (no-op guard) and comparing review rounds in `mutation-and-mode-probes/mutations.md` |
| `json-triple-probes/` | The random-triple probe for the JSON update and unapply, its source, amendment 1, layout sweep |
| `formats/` | Format probes: byte-order marks, section merges, JSON shapes, the TOML random-triple probe |
| `server-probes.md` | Probing `ctxm serve` by hand: setup, starting and stopping it, curl flags, snapshots |
