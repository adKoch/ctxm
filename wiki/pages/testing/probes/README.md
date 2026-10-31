---
covers: [tests/**, crates/cli/**, crates/server/**, crates/core/src/history/**, crates/core/src/apply/**, crates/project-fs/**]
reviewed: 2026-10-13
---
# Probes

Probe topics added from reviews of milestones 3 and 4. Older probe pages sit in `../` (see its README).

| Item | What it covers |
|---|---|
| `cli-binary-probes.md` | Running `ctxm` in isolation: output, closed pipes, hostile names, commands that ask |
| `bom-probes.md` | Byte-order-mark shapes and matrix for the text merge types |
| `update-probes.md` | Probing an update: files the template drops, their base copies |
| `history-lock-probes.md` | Hostile locks, timing of checks over all files, questions for a write port, probing `plan_apply` |
| `project-write-probes.md` | The project files adapter: snapshots, injected failures, symlink cases, mutations |
| `section-merge-probes.md` | Heading edits to probe in section-aligned merges (Markdown update and unapply restore) |
| `unapply-probes.md` | Probing `unapply`: last file of a template, held files, snapshots around refused runs |
| `mutation-and-mode-probes.md` | Mutation probes (no-op guard), on-disk modes under umasks, comparing review rounds |
| `server-probes.md` | Probing `ctxm serve` by hand: setup, starting and stopping it, curl flags, snapshots |
