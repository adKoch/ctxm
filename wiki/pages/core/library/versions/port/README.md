---
covers: [crates/core/src/library/releases.rs, crates/core/src/library/releases/**, crates/core/src/library/tests/release_listing.rs]
reviewed: 2026-11-29
---
# The versions port

How the core learns which versions of a template are released, reads the library as it was at a version or a commit and
stores a release: the ports `ReleaseStore` and `ReleaseWriter` and the core functions on top (REQ-010).

The version model (`../README.md`) is pure: a release's commit and release time reach the core only through this port.
Its two traits sit beside `LibraryStore` and `LibraryWriter` (`../../storage-and-pins.md`), for the same adapter to
implement; the git adapter does (`git-adapter.md`). The port follows `.claude/rules/multi-component.md` (rules 1, 4 and
11).

| Item | What it covers |
|---|---|
| `reading.md` | `ReleaseStore`, `Releases`, `open_version`: listing, order, reading at a version or a commit |
| `commit-pins.md` | `CommitPin`, `CommitPinRefusal`: opening a template's commit pin, and the one wording of its refusal |
| `listing-all.md` | `list_all_releases`, `AllReleases`, `read_listed_once`: every template's releases from one reading of the store |
| `writes.md` | Storing a release: what `store_release` is given and does |
| `write-refusals.md` | Each `ReleaseError` and how it prints |
| `git-adapter.md` | How `GitLibrary` implements the two traits |
| `double.md` | `MemoryLibrary`, the in-memory library with a past |
| `extending/` | Reading order, using releases in core code, changing the port, the shared contract cases, what must not change |

## A release
`Release` is one released version of a template: its `version`, its `commit` (the full id of the library commit it
marks) and `released_at` (a `ReleaseTime`). `rank()` is its place in the order.

## Who holds the port
A core function that flattens a template, builds a lineage or reads a flattened entry's fragments is given a `Library`
(`handle.rs`): the `&dyn LibraryStore` and the `&dyn ReleaseStore` of one library together (`extending/core-code.md`).
The port orders nothing: `reading.md` says where the order lives.
