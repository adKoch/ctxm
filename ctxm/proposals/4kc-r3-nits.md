# 4kc-r3-nits

Proposed by: inspector, task REQ-010-4Kc-e2e-fixtures (inspection r3). Four nits, nothing blocking; quoted verbatim.

## Findings

1. **(nit) `tests/e2e/src/object_ids.rs:97-107`: the guard reads the head's time alone.**
   - It passes when the head is fixed but its id still depends on the clock: a `commit_all` on top of a release the adapter stored, or `signing_at_a_fixed_second()` called after a first commit (`library_repo.rs:51` does not refuse that).
   - It also passes when the library holds another clock-signed object, such as a tag object from a `ctxm` run before the helper.
   - In those cases the per-run chance of the five-digit refusal is back, unnoticed. The fix report's "no future caller can bring the chance back unnoticed" is wider than the code.
   - No caller does any of this today.

2. **(nit, main to judge against its wording) `tests/e2e/src/library_repo.rs:23-25, 109`: one second for every commit, where the ruling said "fixed seconds that keep the commits' order and spacing".**
   - All commits of a fixed fixture tie on time. That matches most clock runs, where the fixture's commits fell in one second.
   - A `commit_all` made after a clock commit (the adapter's release) is signed three years before its parent. A light tag on it would get a release time below every earlier clock release.
   - The doc of `FIXED_SECOND` states only the favourable direction ("a commit the clock signs later is newer").
   - No test today reads such a time or makes such a commit.

3. **(nit) `tests/e2e/tests/object_ids_distinct.rs:10-11`: the `catches:` line still says "fails as ambiguous for the clock's choice of ids".**
   - On a fixed-second library the named break would fail on every run, not by the clock's choice. The break itself (digits for the head that another commit also starts with) is still real and still asserted at line 24.
   - The test's ids also depend on `FIXED_SECOND` and on the library user's name in `LibraryRepo::init`; a change to either has the 1 in 16 chance round 2's nit 3 described, which the header covers only for the file's own bytes.

4. **(nit) `wiki/pages/testing/e2e/fixtures-with-releases.md:23, 25`: two lines run past the page's wrap.** Line 25 is about 165 characters where the rest of the block keeps to about 118. I did not find a width rule in `wiki/guidelines.md`.

Could not judge without running: whether a host's global git configuration (a clean filter, say) changes the fixtures' blob ids. Ids would still be the same on every run on one host.
