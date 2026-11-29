---
covers: [crates/core/src/library/tests/memory_library.rs, crates/core/src/library/tests/memory_library/**, crates/core/src/library/tests/memory_store.rs, crates/core/src/library/tests/release_support.rs, crates/core/src/library/tests/release_store_contract.rs]
reviewed: 2026-11-29
---
# The in-memory library

`MemoryLibrary` is the double of the versions port: a library with a past, for any core test that needs releases, the
library at a commit or a stored release.

It lives in `crates/core/src/library/tests/memory_library.rs`, its write side in `memory_library/storing.rs`, beside
`MemoryStore`, the double of `LibraryStore`. A `MemoryStore` is the library's content at one moment; a `MemoryLibrary`
is a row of them, one per commit, with the releases that mark them. It answers as the port's contract says
(`reading.md`) and knows nothing of git; the contract cases it runs are the ones the git adapter runs
(`release_store_contract.rs`, `extending/contract-cases.md`). `MemoryStore` is a `ReleaseStore` too, with no release and
no commit, for a test that needs no past (`extending/core-code.md`).

## Building one
| Builder | Sets up |
|---|---|
| `MemoryLibrary::new(content)` | the first commit, holding that `MemoryStore` |
| `with_commit(content)` | a later commit: the library moves on |
| `with_release(template, version, second)` | a release of the commit the library is at, released at that second |
| `with_lost_release(template, version)` | a release whose commit the library does not hold |

The owner's example of the order is three releases of one commit:
```
MemoryLibrary::new(content)
    .with_release("coding", "2.1-a", 100)
    .with_release("coding", "2.1-b", 200)
    .with_release("coding", "2.0", 300)
```

## Reading it
- `commit()` is the id of the commit the library is at, as a project or a plan records it. Ids are full, 40 hex digits
  in lower case: `SHARED_PREFIX` (`c0de`), then the commit's place (`01` for the first), then zeros.
- The library as it is now is `open_commit(&library.commit())`, its `library` field; the double is not a `LibraryStore`
  itself.
- `open_commit` keeps the contract's ids (`reading.md`), by the core's `is_commit_id`: a full id or an abbreviation of 4
  or more digits, in either case, opens the one commit it fits. `SHARED_PREFIX` fits every commit, so with two commits
  it is the error an ambiguous abbreviation gives. A release's name, a branch name or any other text finds none.
- `list_releases` gives the releases in the order they were built, which is no order a test may rely on;
  `list_all_releases` gives the same releases by template.

## Storing a release
`MemoryLibrary` is a `ReleaseWriter` too (`writes.md`). It makes the release on a copy of its history, which replaces
the history only once everything is stored, and refuses as the contract says: a library that moved on since `read_at`
(`Stale`), a name it holds no template for (`UnknownTemplate`), a version the template has (`AlreadyReleased`). Every
release makes a commit, also when its text equals the stored one. A stored release is released at second 0.

| Builder | Sets up |
|---|---|
| `with_failing_write(error)` | the next `store_release` fails with that error after it made the commit and marked the release, which are then dropped: a library that broke before keeping them |
| `with_unusable_name(template, reason)` | every `store_release` of the template is refused `UnusableName` with that `NameRefusal` before anything changes, as a store whose naming rules refuse it; the double knows no such rule |

`history()` is everything a write could change, the commits and the releases; it is equal before and after a refused
write. The helper `refused_leaving_history(&library, &release)` in `release_support.rs` stores, checks that the history
is unchanged and returns the error; `refused_plan` does the same for a plan (`../releasing/extending.md`).

A builder is added with the first test that needs the state it sets up (`extending/port-changes.md`).
