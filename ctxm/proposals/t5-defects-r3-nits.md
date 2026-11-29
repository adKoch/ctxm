# t5-defects-r3-nits

Proposed by: inspector, task v0.8-T5-defects (inspection r3). Eight nits, nothing blocking, and three proposals; quoted verbatim.

### Findings

1. **(nit, boundary, latent)** `scripts/browser/fixtures/root.mjs:52-53`. The comment says git never looks above the root "whatever folder it runs in". That is false for git run in the root folder itself.
   - Git's ceiling counts only for a folder strictly below it. From `<root>/lib` or `<root>/<project>` it holds; from `<root>` git climbs into the checkout.
   - Nothing runs git there today: `Root.git` always uses `-C <root>/lib`. A later fixture running `git -C <root>` would not be held.
   - A ceiling at the root's parent would cover the root too.
   - The comment also reads as covering `ctxm serve`. ctxm's libgit2 does not read the variable (above).

2. **(nit, pattern)** `scripts/browser/fixtures/root.mjs:53` against `scripts/lib/advisories-upstream.sh:48-54`. The variable is a `:`-separated list, so a checkout path holding a `:` silently turns the ceiling off.
   - The project's other use of this variable refuses such a path (`require_ceiling_nameable`); this one says nothing.
   - The `lib/.git` check still refuses, so nothing escapes. The ceiling test runs in the temporary folder and would not notice.

3. **(nit, behaviour to know)** `scripts/browser/fixtures/root.mjs:122`, `library-file.mjs:28,32` with `scripts/browser/lib/driver-run.mjs:67` and `check.mjs:29-35`. A fixture's refusal is now a `Refusal`, and the runner rethrows a `Refusal`.
   - One driver's fixture mistake now ends the whole check with one `error:` line: no summary, and no verdict from the other drivers.
   - Before, a fixture error failed only its own driver.
   - This matches "a refusal of a guard ends the check" in `driver-run.mjs:51-52`. But `boundary.md` and `extending.md` do not say it for fixtures.

4. **(nit, pattern)** `scripts/browser/fixtures/library-file.mjs:38-41` and `scripts/browser/tests/fixtures.test.mjs:42,100`. A second way beside existing patterns.
   - `isStrictlyUnder` repeats `isInside` (`scripts/browser/lib/guards.mjs:123-126`).
   - The guard reads the file system itself. `guards.mjs`'s guards are pure and take links "resolved by the caller" (`refuseProfileOutsideCache`, `:76-84`).
   - The tests write the refusal matcher inline twice instead of using `refusedFor` (`tests/refusals.mjs:11`), which `extending.md:27` names as the way.
   - `libraryFile` is exported but imported nowhere.

5. **(nit, test gaps)** `scripts/browser/tests/fixtures.test.mjs`. Three cases the code handles have no saved case:
   - a `.git` that is a file: a loosening to "a folder or a file" at `root.mjs:121` passes every test;
   - a link inside the library to a file inside it: which of the two is deleted is not pinned;
   - a folder strictly under the library, such as `.git/objects/ab`.

6. **(nit)** `scripts/browser/tests/fixtures.test.mjs:64-68`. The `catches:` line names a break that two checks each cover. Dropping the `""` and `..` arms of `isStrictlyUnder` alone leaves the test passing; the fix report's own seed table shows this.

7. **(nit, boundary, latent)** `scripts/browser/fixtures/root.mjs:119-124` and `library-file.mjs:25`. A `<root>/lib` that is itself a link passes both guards.
   - `lstat` follows the link in the middle of `lib/.git`, and `realpathSync(library)` then takes the link's target as "the library".
   - Only a fixture could make such a link, so it is not reachable by forgetting a list entry.
   - The module header's "deletes nothing outside its own root" (`library-file.mjs:3`) rests on the caller's `library` being a real folder of the root.

8. **(nit)** `scripts/browser/tests/fixtures.test.mjs:107-111` and `scripts/browser/drivers/steps/csp.mjs:48`.
   - The linked-`.git` test sends `status`, which writes nothing even when let through, and asserts nothing about the repository above. It shows the refusal but not "nothing written"; `root.commit` with the assertions of `:102-103` would.
   - The new parameter is named `document` in a file whose in-page strings use the browser's `document`; `which` or `documentName` reads without the doubt.

### Could not judge without running
Proposed: set the fixtures' git ceiling at the root's parent and refuse a root path holding a `:`, as `require_ceiling_nameable` does for the audit. Then "never above the root" is true for every folder git may run in (findings 1, 2). It changes every driver's environment again, so it is outside this round.
Proposed: one containment predicate for the browser check. Move `isStrictlyUnder` and `isInside` into one exported function in `scripts/browser/lib/guards.mjs`, with the fixture guard as a pure `refuse…` there and links resolved by its caller, and `refusedFor` in its tests (finding 4). No behaviour changes; it touches `guards.mjs` and its tests, outside this fix.
Proposed: saved cases for a gitfile `.git`, a link inside the library and a folder under it in `scripts/browser/tests/fixtures.test.mjs` (finding 5), and `root.commit` with the repository-above assertions in the linked-`.git` test (finding 8).
