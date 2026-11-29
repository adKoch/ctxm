---
covers: [crates/library-git/src/write.rs, crates/library-git/src/write/**, crates/library-git/src/workdir.rs, crates/library-git/src/placement.rs]
reviewed: 2026-11-27
---
# Git writer probes

What to probe when `LibraryWriter` or `ReleaseWriter` on `GitLibrary` changes: `store_copy`, `store_description`,
`store_template` and `store_release`.

Re-probe on any change to a write (`store_copy`: `../../../core/library/writes/writing-copies.md`; `store_template`: its
probes are in `../../../core/library/writes/storing-authored-templates.md`, Tests). Setup and probe crate:
`../git-adapter-probes.md`. A change to a shared helper (`placement()`, `make_executable`, `holds_committed`,
`ManifestChange`) re-probes every write.

| Item | What it covers |
|---|---|
| `copies.md` | Refused copies, the user's own changes, modes under three umasks, the cached index, bare repositories |
| `descriptions.md` | The refusals of a description save and how they were probed |
| `releases.md` | A release's refusals, its names, failures after the commit and the races before the references move |
| `extending-releases.md` | Reading order of the release write, adding a refusal or a step, what must not change |
