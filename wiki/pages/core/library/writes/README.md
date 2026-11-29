---
covers: [crates/core/src/library/author/**, crates/core/src/library/writer.rs, crates/library-git/src/write.rs, crates/library-git/src/write/**]
reviewed: 2026-11-27
---
# Writing to the library

The three ways the core and the git library change the library: a stored copy, a changed description and an authored
template.

The core plans each write and a `LibraryWriter` stores it as one commit on the checked-out branch (ADR-005, ADR-019). A
release is the fourth, through its own port (`../versions/port/writes.md`); a new `WriteError` variant changes the API's
error words (`crates/server/src/api/refusal.rs`, `../../../server/api-contract.md`).
The helpers the git side shares (refusing uncommitted work, the execute bit, occupied paths) live in
`crates/library-git/src/write/`; a change to one re-probes all three
(`../../../testing/library-probes/git-writer-probes/README.md`).

| Item | What it covers |
|---|---|
| `writing-copies.md` | How the git library stores a copy: one commit, refusals, index handling, modes |
| `editing-descriptions.md` | Changing a template's description: the text kept byte for byte, one commit, refusals |
| `authoring.md` | Planning a template written in ctxm: the input and the refusals |
| `authoring-plan.md` | The plan an authoring returns: manifest, writes, removals, code marks |
| `storing-authored-templates.md` | How the git library stores that plan: one commit, unsaved and stale refusals, undo |
