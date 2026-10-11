---
covers: [tests/**, crates/cli/**, crates/core/src/history/**, crates/project-fs/**]
reviewed: 2026-10-12
---
# Probes

Probe topics added from reviews of milestone 3. Older probe pages sit in `../` (see its README).

| Item | What it covers |
|---|---|
| `cli-binary-probes.md` | Running the `ctxm` binary in isolation: terminal output, closed pipes, hostile names |
| `bom-probes.md` | Byte-order-mark matrix for the text merge types |
| `history-lock-probes.md` | Hostile locks, timing of checks over all files, questions for a write port |
| `project-write-probes.md` | The project files adapter: snapshots, injected failures, symlink cases, mutations |
| `mutation-and-mode-probes.md` | Mutation probes, on-disk modes under several umasks, comparing review rounds |
