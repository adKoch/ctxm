# 4kd-r2-nits

Proposed by: inspector, task REQ-010-4Kd-pin-refusals-name-template (inspection r2). Eight nits, nothing blocking, and four proposals; quoted verbatim.

## Findings

**1. (nit) `crates/core/src/library/releases/store.rs:64-68` and `crates/core/src/library/releases/listing.rs:127-133`: two commit sentences still live outside `CommitPinRefusal`.**
- `OpenCommitError::Ambiguous`'s Display is word for word the asked sentence at `commit_pin.rs:118`.
- `missing_commit` keeps the old "which a template of the project is pinned to" sentence.
- Both are reached only for a resolved full id, so only on a store that fails mid-run. The duplicate can still drift (clean-code 15).

**2. (nit) `crates/core/src/library/releases/commit_pin.rs:36,120-122,139-142`: `CommitProblem::NotACommitId` has no producer in the core.**
- `CommitPin::open` never yields it. Its only producer is the CLI arm at `crates/cli/src/commands/unapply/taking_out.rs:60`, which is unreachable through a validated lock.
- The `Asked` sentence for it has no producer anywhere. A `--commit HEAD~1` is `NotHeld`.
- These are core words kept alive only by the words test.

**3. (nit) `crates/core/src/apply/error.rs:18`, `crates/core/src/update/error.rs:17-19`, `crates/core/src/library/error.rs:28-29`: one refusal type reaches a caller by two routes.**
- Asked comes as `ApplyError::CommitPin` or `UpdateError::CommitPin`. Recorded comes as `ApplyError::Library(LibraryError::CommitPin)`, then `UpdateError::Plan(..)`.
- The origin is told twice (field and route), and nothing stops an asked refusal in the library variant.
- A caller matching `UpdateError::CommitPin(_)` for "a pin was refused" misses the recorded ones.
- It is boxed in one enum and not in the other two.
- No behaviour is wrong today: every printer uses `to_string()`.

**4. (nit) `crates/server/src/api/refusal.rs:25-29`: the 500 arm for `LibraryError::CommitPin` is dead and untested.**
- No caller of `refusal::library`, `copy`, `compose`, `authoring` or `writing` reads a project's pins.
- The comment's "no operation answers differently" holds only because no operation gets there.
- If a route ever does, a pin the user can mend is answered as a server error. The fixer's proposal `library-commit-pin-http-status` holds that decision.

**5. (nit) `crates/server/tests/contract/draft_commit_pins.rs:44-47,63-72`: the ambiguous test would pass if the pin were refused as "not held".**
- `named` ends at "the commit", which both sentences share, and the equality with `draft show` holds either way.
- Its `catches:` line (no template, or planned at a guess) is still true. The word "ambiguous" is asserted only in the CLI e2e.

**6. (nit) `crates/core/src/library/tests/commit_pin_words.rs`: nothing tests `LibraryError::CommitPin(..).raw_message()`.**
- By reading it is right: template and commit as they came, cut at the same character.
- No adapter prints the raw form of this variant today.
- `crates/core/src/update/tests/pin_refusals.rs:88` compares two strings from the same function, so it holds the template and the origin but not the route.

**7. (nit) `crates/cli/src/commands/unapply/taking_out.rs:49-68`: `pin_refused` words every first-left pin as a commit pin.**
- `left.pin.commit()` of a version pin is its release's commit.
- If the library lacks that commit, the line says "the project pins the template to the commit …" before `check_version_pins` can say the release is gone.
- `library-git/src/library.rs:77` also maps a commit git could not read to `UnknownCommit`, so the line then says "does not hold; restore that commit".
- The order and the mapping were there before; the words are new. Cases 17 and 22.

**8. (nit) `crates/core/src/library/error.rs:14` and `crates/core/src/library/releases/commit_pin.rs:12`: the two modules now import each other.**
- `error` needs `CommitPinRefusal`; `commit_pin` needs `error::Names`.
- The other `LibraryError` sentences live under `error/` (`sentences.rs`, `entry_problem.rs`).

Checked and clean:
- No `unwrap`, `panic!` or `{:?}` in the product changes; `CommitPinRefusal` carries facts, not a formatted string.
- No changed file I opened is over 200 lines.
- No new dependency edge between crates; the CLI maps adapter errors onto the core's type and decides nothing.
- `TemplateName::of_reference` and `linked_versions.rs:55-61` are right.
- `pin_template_to` has no stale caller in code.

Not judged without running: the exact printed lines, that the new tests pass, and that the commit touched nothing outside the files I opened.

Proposed: carry a refused commit pin by one route (drop `ApplyError::CommitPin` and `UpdateError::CommitPin` for `LibraryError::CommitPin`, or the reverse), so a caller matches one variant and the origin is told once; no status or word changes.
Proposed: take the ambiguous sentence out of `OpenCommitError`'s Display and word `unopened` and `missing_commit` as the store's own failure, so `CommitPinRefusal` is the only place a commit pin's words live.
Proposed: drop `CommitProblem::NotACommitId` and let the CLI's unreachable arm pass the adapter's `OpenError` through, or keep it and say in the type's doc that only an adapter produces it; the core carries words no core path reaches.
Proposed: ask the owner whether `unapply --template` should check the version pins of the templates left before the library is opened at the first one's pin, so a version pin whose release commit is gone is refused as a gone release rather than in commit-pin words; it changes which refusal answers.
