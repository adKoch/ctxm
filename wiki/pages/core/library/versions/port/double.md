---
covers: [crates/core/src/library/tests/memory_library.rs, crates/core/src/library/tests/memory_store.rs, crates/core/src/library/tests/release_writing.rs]
reviewed: 2026-11-22
---
# The in-memory library

`MemoryLibrary` is the double of the versions port: a library with a past, for any core test that needs releases, the library at a commit or a stored release.

It lives in `crates/core/src/library/tests/memory_library.rs`, beside `MemoryStore`, the double of `LibraryStore`. A `MemoryStore` is the library's content at one moment; a `MemoryLibrary` is a row of them, one per commit, with the releases that mark them. It answers as the port's contract says (`README.md`) and knows nothing of git.

## Building one
| Builder | Sets up |
|---|---|
| `MemoryLibrary::new(content)` | the first commit, holding that `MemoryStore` |
| `with_commit(content)` | a later commit: the library moves on |
| `with_release(template, version, second)` | a release of the commit the library is at, released at that second |
| `with_lost_release(template, version)` | a release whose commit the library does not hold |

The owner's example of the order is three releases of one commit:
`MemoryLibrary::new(content).with_release("coding", "2.1-a", 100).with_release("coding", "2.1-b", 200).with_release("coding", "2.0", 300)`.

## Reading it
- `commit()` is the id of the commit the library is at, as a project or a plan records it. Ids are full, 40 hex digits, the first commit ending in `01`.
- The library as it is now is `open_commit(&library.commit())`; the double is not a `LibraryStore` itself.
- `open_commit` finds a commit by its full id only: a release's name, a branch name or a shortened id finds none.
- `list_releases` gives the releases in the order they were built, which is no order a test may rely on.

## Storing a release
`MemoryLibrary` is a `ReleaseWriter` too (`writes.md`). It checks everything before it changes anything, and refuses as the contract says: a library that moved on since `read_at` (`Stale`), a name it holds no template for (`UnknownTemplate`), a version the template has (`AlreadyReleased`). A released text that differs from the stored one makes a commit; an equal one makes none.

| Builder | Sets up |
|---|---|
| `with_clock_at(second)` | the clock that gives a stored release its time; 0 unless set, and it stands still |
| `with_failing_write(error)` | the next `store_release` fails with that error and stores nothing, as a library that broke would |

`history()` is everything a write could change, the commits and the releases; it is equal before and after a refused write. The helper `refusal(&library, &release)` in `release_writing.rs` stores, compares the history and returns the error.

A builder is added with the first test that needs the state it sets up (`extending.md`).
