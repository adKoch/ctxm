---
id: TSK-076
title: "Library: descriptions written one way, a symlinked template refused as unknown, write docs for two writes"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-076-library-corrections-descriptions
depends_on: [TSK-069, TSK-070]
scope: [crates/core/src/library/copy/template_text.rs, crates/core/src/library/manifest/description.rs, crates/core/src/library/paths.rs, crates/core/src/library/tests/copy_modes.rs, crates/core/src/library/tests/format/description.rs, crates/library-git/src/write/committed.rs, crates/library-git/src/tests/describe.rs, crates/library-git/src/library.rs, wiki/pages/core/library/**, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/testing/git-writer-probes.md]
wiki:
  - wiki/pages/core/library/writing-copies.md   # the write side of the git library; sibling of the description write
  - wiki/pages/testing/library-path-probes.md   # symlink and hidden-path probes (is_hidden, symlinked template.toml)
  - wiki/pages/core/library/template-toml.md   # how description is stored in template.toml
  - wiki/pages/core/library/storage-and-pins.md   # read side: listing and unknown templates
  - wiki/pages/testing/probes/project-write-probes.md   # refusal probe style
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-070 worker
  - TSK-070 reviewer
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/editing-descriptions.md   # closest model: the description save, its text and refusals (TSK-070)
- wiki/pages/core/library/following-and-copying.md   # the compose side, where the description is first stored (TSK-069)
- wiki/pages/testing/git-writer-probes.md   # the probe page this task completes
- wiki/pages/architecture/ports-and-adapters.md   # the write port whose docs change

## Goal
After TSK-069 and TSK-070, three loose ends of the description work are tied: a description is written into
`template.toml` the same way at compose and at save (proposed `description-escaping-one-way`); saving the
description of a template whose committed `template.toml` is a symlink is refused as an unknown template, as the wiki
and the listing say (proposed `symlinked-template-save-not-found`); and the write port's docs and the git writer's
probe page describe both writes, not only the copy (proposed `writer-docs-after-descriptions`).

## Acceptance criteria
```gherkin
Scenario: the same text is stored the same way
  Given a description with invisible characters, control characters, quotes and several lines
  When it is stored at compose and, for another template, saved later
  Then both template.toml files hold it in the same escaped form, and both read back exactly

Scenario: a symlinked template.toml is an unknown template
  Given a library whose committed local/templates/ln/template.toml is a symlink
  When I save a description for ln
  Then nothing is written and the refusal is UnknownTemplate (404 template-not-found)

Scenario: the docs describe both writes
  When I read the write port's docs, the git library's doc comment and the git writer's probe page
  Then each describes storing a copy and saving a description, and scripts/check.sh passes
```

## Constraints
- Behaviour unchanged otherwise: the text read back is the text given; no API change. The core does no IO.

## Out of scope
- The API docs and the stub (TSK-077). The screens.

## Testing notes
- Core and git library unit tests; the reviewer's probe recipe in agents/reviewer/git-writer-scratch-probe-crate.md.

## Release notes
- None (internal clean-up).

## Log
- 2026-10-31: written by the Leader from three proposed corrections (TSK-070 worker; TSK-070 reviewer finding 1; the
  TSK-070 worker's note on compose escaping), plus the TSK-070 reviewer's suggestion to make `paths::is_hidden`
  pub(crate) (paths.rs in scope). Correction, standing approval. Milestone 2, wave 3. Librarian references before
  dispatch.
- 2026-10-31: librarian batch 8ffb463 set/rechecked `wiki:` and Must read (no flags).
- 2026-10-31: dispatched to worker (worktree), milestone 2 wave 3.
- 2026-10-31: submission 96b6aa2 (compose writes the description through `Manifest::description_string`, same bytes
  as a save; `paths::is_hidden` pub(crate); `committed_template` accepts only regular blobs, symlink → UnknownTemplate;
  docs for both writes; checks pass; describe.rs 215 lines). Note: agents/reviewer/git-writer-scratch-probe-crate.md
  is now out of date on the symlink case (for the librarian). Worker's lines:
  Wiki: must-read wiki/pages/core/library/editing-descriptions.md — a name with no regular template.toml in the tip is UnknownTemplate (404 template-not-found), and compose escaped differently from a save
  Wiki: must-read wiki/pages/core/library/following-and-copying.md — compose puts `description` into `[template]` and it reads back exactly
  Wiki: must-read wiki/pages/testing/git-writer-probes.md — it listed copy (write.rs) probes only, and now has a description-save section
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — it named only `store_copy(&CopyPlan)` as the write port
  Wiki: read wiki/pages/core/library/storage-and-pins.md (a symlinked template.toml is not listed), wiki/guidelines.md (front matter, word limit)
  Wiki: updated wiki/pages/architecture/ports-and-adapters.md, wiki/pages/testing/git-writer-probes.md, wiki/pages/core/library/editing-descriptions.md, wiki/pages/core/library/following-and-copying.md
  Wiki: saved ~5 min (editing-descriptions.md)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on 96b6aa2. Non-blocking: editing-descriptions.md:20-21 still names
  `escaped_keeping_lines` (now `paths::is_hidden`); line 34 over 120 characters; `regular_file` repeats
  `tree::node_of`'s mode logic (later clean-up). Reviewer updated agents/reviewer/git-writer-scratch-probe-crate.md
  (symlink case). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/editing-descriptions.md — a name with no regular `local/templates/<name>/template.toml` in the tip is UnknownTemplate (404 template-not-found); I checked `regular_file` against this.
  Wiki: must-read wiki/pages/core/library/following-and-copying.md — compose puts `description` into `[template]` and it reads back exactly; the existing and new compose tests both assert this.
  Wiki: must-read wiki/pages/testing/git-writer-probes.md — the page now covers `write/**`, and its new "Saving a description" section matches the tests in describe.rs.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — `LibraryWriter` had only `store_copy` described; it now lists both writes, which matches `writer.rs`.
  Wiki: read agents/reviewer/git-writer-scratch-probe-crate.md (the TSK-070 symlink result)
  Wiki: saved ~5 min (editing-descriptions.md)
- 2026-10-31: merged into main.
