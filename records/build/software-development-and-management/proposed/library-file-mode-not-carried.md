---
id: TSK-nnn
title: The library model carries no file mode, so an executable fragment loses its executable bit when copied or applied
status: proposed
requirement: REQ-001
release: <before apply of executable fragments>
milestone: <n>
branch:
depends_on: [TSK-022]
scope: [crates/core/src/library/**, crates/library-git/**, wiki/pages/core/library/**]
wiki: [wiki/pages/core/library/joining.md, wiki/pages/core/library/storage-and-pins.md, wiki/pages/security/README.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-022 reviewer]
approved_by:
---
## Must read

## Goal
`LibraryStore` returns only fragment bytes; the git file mode is dropped on every read. Join by copy (TSK-022)
therefore writes every copied fragment as mode 100644. Probed on commit 174a2a1: a source fragment
`local/fragments/b/hook.sh` committed as 100755 is copied to `local/fragments/new/b/hook.sh` as 100644, silently.
The same loss will happen when apply writes a fragment into a project.

Why it matters: an executable fragment (a hook script, a helper in a skill) stops being executable in the copy and,
later, in the project, which changes what the copied content does. ADR-008 also names executable files as
code-running changes to mark in every diff, which needs the mode to be known. The outcome wanted: a fragment's
executable bit is either carried faithfully through copy and apply (and shown in the review step), or refused with a
clear message — never dropped silently.

## Acceptance criteria
```gherkin
Scenario: an executable fragment keeps its mode in a copy
  Given a source template whose fragment is committed with mode 100755
  When the template is copied
  Then the copied fragment is committed with mode 100755, or the copy is refused naming the fragment
```

## Constraints
- Decide with the apply work (ADR-008 marking of executables).

## Out of scope
- Symlinks and submodules (refused already).

## Testing notes
Build the source tree with `git2` (`treebuilder` insert with mode 0o100755) and compare the copy's tree entry mode.

## Release notes
Executable fragments keep their executable bit.

## Log
