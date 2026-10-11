---
covers: [tests/**, crates/cli/**, crates/core/src/history/**, crates/core/src/apply/**, crates/project-fs/**]
reviewed: 2026-10-11
---
# Probes

Probe topics added from reviews of milestone 3 (apply plan included). Older probe pages sit in `../` (see its README).

| Item | What it covers |
|---|---|
| `cli-binary-probes.md` | Running the `ctxm` binary in isolation: terminal output, closed pipes, hostile names, commands that ask |
| `apply-plan-probes.md` | Probing `plan_apply`: new and existing targets, skipped fragments |
| `bom-probes.md` | Byte-order-mark matrix for the text merge types |
| `update-probes.md` | Probing an update: files the template drops, their base copies |
| `history-lock-probes.md` | Hostile locks, timing of checks over all files, questions for a write port |
| `project-write-probes.md` | The project files adapter: snapshots, injected failures, symlink cases, mutations |
| `mutation-and-mode-probes.md` | Mutation probes (with a no-op guard script), on-disk modes under several umasks, comparing review rounds |
