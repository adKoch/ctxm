# Main's decisions for release 0.8 (owner's delegation, 2026-11-27)
The owner: "do what you deem optimal for this release and later create a report on it. Do this instead of asking".
Each entry: the question, the decision, why, and where it is carried out. The report to the owner is written from this
file at the RC.

## Q-O19: RUSTSEC-2026-0592 in `url` 2.5.8 (newest advisory data)
- Before the delegation the owner answered "Accept with reason"; the draft showed a patched `url` 2.5.9 within git2's
  requirement, with nothing in ctxm calling the affected `Url::origin`.
- Decision: upgrade `url` to 2.5.9 (with `form_urlencoded` 1.2.3) in one change with the advisory refresh; no accepted
  entry.
- Why: the fix removes the finding instead of carrying an exception; the change is a patch version of a transitive
  dependency, the only behaviour it changes is in a function nothing calls; the accepted list stays empty.
- Carried out: `v0.8-url-upgrade` (problem-solver), then inspector ∥ reviewer.

## Q-O16: escaped defects and owner questions per plan, not per item (AD-B3)
- Decision: accept per plan.
- Why: the roll-up (AD-B1) counts them for the whole plan only; counting them per item needs sources the collector does
  not have; the per-item figures that exist (cost, rounds) are shown per item.
- Carried out: AD-B3 as it stands; its docs already say so.

## Q-O17: what the comparison puts side by side when plans and task names differ (AD-B3, blocking finding 4)
- Decision: every setup's plans stand side by side in one plan-figures table, one column per setup and plan, whatever
  the plans are named; items are matched by task name where they match, and an item no other column has is listed once
  in its own column (`none` elsewhere).
- Why: requirement 6 asks for setups side by side; later releases of one project and different projects never share
  plan or task names, so matching by name alone shows nothing side by side in the uses the set names.
- Carried out: AD-B3 fix round 2 (problem-solver, library), then the AD-B4 inspector.

## Q-O12: the collector's double count and lost calls across fork chains
- Decision: keep a record of counted calls by id beside `tasks.csv`, so a call is counted once and never lost.
- Why: a silent loss of calls makes the comparison wrong in a way no one can see; the record is the inspector's root
  fix and costs one small file in `ctxm/metrics/`.
- Carried out: an AD fix item after AD-B3 (library), planned by main with proposal `collector-tool-line` and Q-O13's
  task-form rule.

## Q-O15: raw hidden characters in the archive `agents/tester/`
- Decision: replace them by their visible escapes and let `scripts/check-hidden-characters.sh` read `agents/` and
  `records/` too.
- Why: runnable `.mjs` and `.sh` with raw bidi or zero-width characters are a hidden-code risk; "add nothing" is about
  new records, and an escape keeps the archive's meaning.
- Carried out: `v0.8-archive-hidden-characters` (problem-solver), after W2 frees the scripts area.

## Q-O10: the metrics fingerprint per template (open since milestone 1, blocks AD-A8 only)
- Main decides it after 4A, under the delegation, and records it here.
- `url` floor (`url >=2.5.9` as a direct dependency, proposed by the problem-solver): not taken. It would add a direct dependency edge only to hold a floor; the audit already fails if a later lock goes back to 2.5.8.

## W2's gaps and questions (librarian `v0.8-W2`, 2026-11-27)
1. `docs/setup.md:25` says `setpriv` is used "by no script yet", but the browser check uses it.
   - Decision: correct the line.
   - Carried out: `v0.8-W2-docs-followups` (problem-solver).
2. `CLAUDE.md` says end-to-end tests are the release-tester's, but `tests/e2e`'s Rust tests run in the minimal tier.
   - Decision: keep the wiring. The Rust e2e tests stay in `scripts/check.sh`, which takes 78-117 s of its 300 s
     budget; `wiki/pages/development/tiers.md` is the record of what runs where. The release-tester keeps the scripted
     journeys, the browser check and its own runs. The `CLAUDE.md` line is the project's own layer (managed), so it is
     not changed inside 0.8.
   - Why: moving fast, deterministic tests out of the minimal check would catch less on every change and gain nothing.
     A ctxm write needs the owner to see the draft.
   - For the RC report: an own-layer draft that words the line as "the release-tester's journeys and browser checks".
3. `behaviours.md` lists `use-two-versions` as built "in the core" at milestone 3.
   - Decision: that counts. REQ-010's behaviour list names `use-two-versions` for the core only (request.md line 174).
     4B adds its clash warning, and the final test checks it.
4. How an accepted-advisory entry lands with a `flake.lock` refresh.
   - Decision: an accepted entry lands in the same commit as the refresh that brings the advisory, because before
     that data the entry matches nothing and the audit fails. An upgrade lands first, by itself; then the refresh is
     committed as a change of its own (both commits pass). This follows the url-upgrade inspector's nit, which shows
     the upgrade's `Docs:` line is wrong for an upgrade. Elsewhere `flake.lock` stays a change of its own (nix rule 3).
   - Carried out: `v0.8-W2-docs-followups` splits `accepted-advisories.md` and words `development/scripts.md:30`,
     `docs/scripts.md:268,279` and `update-advisories.sh`'s comment and output this way.
5. Code comments in `crates/*/src/releases.rs` name `port/README.md` for text that moved to `port/reading.md` and
   `port/git-adapter.md`.
   - Decision: point them at the new pages, in the same docs item.

## AD-B3 inspector round 3 nits (2026-11-27)
- Merged on 0 blocking (library 8b5bf1f). Nit 1 (a column order across setups that follows the fingerprint, not the
  release) is left as documented ("within a setup"). Ordering setups by release needs a release order across projects
  that the set does not define. All four nits are saved as proposal `compare-r3-nits` for the group's sorting.
- W2 point 5, correction (problem-solver `v0.8-W2-docs-followups`): only `crates/library-git/src/releases.rs` named
  moved text; `crates/core/src/library/releases.rs` covers the whole port, whose introduction is still in
  `port/README.md`, so it stays. Accepted. The extra stdout line `update-advisories.sh` now prints after a refresh is
  accepted as wording, not a behaviour change (the refresh tests match the first line).

## Ignored archive scratch `agents/tester/tmp-task/` (inspector, `v0.8-archive-hidden-characters` r1)
- Decision: keep it where it is, untouched. It is the old tester's untracked scratch (hostile test inputs) in the
  owner's main checkout; deleting or moving it is not needed for 0.8. The widened check must pass in the main checkout
  with it present; how is the problem-solver's fix of the blocking finding.

## Replan after milestones 2 and 3 (planner `v0.8-replan-m3-end`, 2026-11-27)
- Taken as written; appended to `ctxm/plans/v0.8.md` (old waves 15-23 and "Proposals sorted" marked superseded).
- Q-O12: the owner first answered "Accept the limit"; main's later decision under the delegation (the counted-calls
  record, AD-A10) supersedes it. Say so in the RC report.
- Placed (a) proposals stay as files until their item merges, so the item's worker reads them verbatim; then deleted.
  The six the planner found done or placed are deleted now.
- The milestone 2/3 task folders (including `REQ-011-T2-unapply-refusals`) were deleted before the planner asked to
  keep them; their nits live on in the proposal files and plan notes, which are the items' sources now.
- The (b) proposals (51): main decides them in one pass before the RC, logged here.

## 4A's decisions (foundation-worker `REQ-010-4A-version-pins`, submission 2dbb781a + d7243cf6)
1. Test labels `"c1"`/`"c2"` renamed to `"c1c1"`/`"c2c2"` (commit d7243cf6): accepted. The approved abuse case "a
   commit pin that is too short or not hex" makes those labels invalid input; the rename keeps every assertion's
   meaning (two follow the label) and passes on the old code. It is not an edit to make a failing check pass, so
   clean-code rule 19 holds; lowering the shortest commit id instead would drop an approved refusal.
2. A version pin whose release was deleted is refused (`PinError::Gone`): accepted, fail closed; nothing shows the
   recorded commit is still that version.
3. Until 4C, `update` on a version-pinned template writes a commit pin and such a project is never "up to date":
   accepted as interim (only hand-edited locks reach it); 4C must end it, and its caselist checks it.
4. Take-out keeps the other templates' recorded pins: accepted (identical for 0.7 projects, right for mixed pins).
5. `InvalidField` names the template: accepted.
6. The page `version-pins.md` became the folder `version-pins/`: 4C reads `version-pins/README.md`.
7. 2C's notes for 4A not done (all but nit i): the core parts go to 4J (core tidy), the e2e and fixture parts to 4M
   (e2e helpers); saved as proposal `2c-notes-left-by-4a`.
- Proposal `one-commit-id-check` (core `is_commit_id` repeated in library-git and `MemoryLibrary`): placed in 4K
  (release store, "a commit pin must be a commit"). 4A's `Docs:` lines go to W3.

## 4A inspection r1 nits (merged ea92c38a, 1 round, 0 blocking, 5 nits)
- Nit 1 (on take-out the remaining templates are read at the first one's commit while each keeps its own pin) and
  nit 3 (the CLI `Planner` and the API's incoming build their own target pins): to 4C, which makes pins differ; 4C
  reads each template at its own pin and has the review and `getIncoming` show the pin `pins_after` records.
- Nit 2 (an abbreviated commit beside a version is always refused as "moved"): decided, require the full 40-digit
  commit id beside a version in `check_pin` (a tightened check, fail closed; a version pin is always written by ctxm
  with the full id) and fix the `lock/mod.rs` example; to 4C, where ctxm starts writing version pins.
- Nits 4, 5 (stale module doc path; the draft-commit comment): to 4J.
- Caselist saved for T-4: `ctxm/tmp/v0.8-T-4/caselist-4A-inspector.md`. Docs lines to W3.

## Q-O10: the metrics fingerprint after 0.8 (decided after 4A, as planned)
- Decision: the fingerprint names each applied template's name, its version (none for a commit pin) and its commit;
  the single library commit is dropped. A lock before format 8 gives each template the one commit, no version.
- Why: comparing template versions is AD-REQ-009's goal (amendment 1.2); after 4A one project can hold templates at
  different versions, so one library commit no longer says which setup ran.
- Carried out: AD-A8 (after AD-B7), reading lock format 8 as 4A's submission describes it.

## Q-M6: does the RC wait for AD-C6?
- Decision: no, as the plan reads it. If AD-C6 has run, the final test covers AD-REQ-009 requirements 4-5 and the RC
  record takes its numbers from `ctxm/metrics/v0.8.md`, marked partial; otherwise the RC record says metrics start
  after 0.8.

## AD-A10's decisions (foundation-worker `AD-REQ-009-A10-counted-calls`, f10ce94)
- Compaction ids are in the counted-calls record beside call ids: accepted. They are uuids checked to their shape,
  carry no text (requirement 4 holds as it did for session ids), and without them the `compactions` column keeps the
  copy and chain miscounts Q-O12 set out to close.
- The one narrow case left documented (a session ended before the start, copied with renamed records and deleted
  before any collection saw the copy): accepted as a documented limit; nothing on disk tells the two apart.
- Totals that depend on whether a collection ran between a fork and its resume: accepted, as written on the format
  page; each case is the same in both id orders, as done-when asks.
- Two concurrent collectors now leave a state the next collection refuses: accepted (fail closed, seen, not silent).
- Its two proposals (`standins-stop-nth-rename`, `empty-metrics-file-words`): placed in AD-B7.
- AD-A10 inspection r1 (0 blocking, 5 nits): merged. Nit 1 shows the compaction-id check is wider than the uuid shape
  main's ruling assumed: decided, narrow `is_record_id` to the uuid shape in AD-B7 (the record holds no secret-shaped
  value then). Nits 2-5 and the size-cap proposal to AD-B7. Caselist for AD-T-B saved.

## AD-B5 (publish the collector to the store) and AD-T-B (2026-11-27)
- Decision: AD-B5's publish to the real store (`~/.local/share/ctxm/library`) and AD-C3's `ctxm update` here wait
  for the owner's review of the collector files at the RC. They are code-running files (network-security rule 10:
  they run only after a local person's review; CLAUDE.md: ctxm writes only after the owner saw the plan), and the
  delegation keeps the security rules. The release does not wait for them (Q-M6).
- So AD-T-B runs now on library main 99828bc with a throwaway store and home of its own, built from the library's
  `ctxm/` tree, never the real store. The library diff for the owner (collector files marked code-running) goes into
  the RC report.
- B1's inspector caselist was never saved to a file (its report said "saved as caselist-inspector.md"; no such file
  is in the B1 folder). AD-T-B covers B1 from the request set's acceptance and B1's abuse cases as the plan names them.
- 2026-11-27, slot slip: AD-B7 took 4M's slot while 4M was in review, so 4M's fix round 1 makes four writers at once
  (5T, 4B, AD-B7, 4M's problem-solver). Their files do not overlap. From now an item keeps its slot until it merges;
  nothing new starts until two of the four are done.
- 4M fix r1 touched a seventh test file outside the plan's list (`cli_update_all_refusals.rs`), the same kind as nit 11's six: accepted.

## AD-T-B (library 99828bc): 2 defects, observations (2026-11-28)
- Every acceptance bullet passed. Defects go to `problem-solver` as one fix item in the library,
  `AD-REQ-009-TB-fixes`, after AD-B7 merges (one writer in the collector area); retested at AD-T-C.
- Defect 1 (no way to collect again a project collected before `counted.csv`): no project has such metrics (none
  collected before A10, as the tester confirms), so no migration is built. The fix item makes the comparison's
  refusal and the docs say what to do with such a folder; the problem-solver picks the words.
- Defect 2 (one bad agent-file commit blocks every later collection while its transcripts exist): a defect; fixed in
  the same item. Recovery must not drop the refusal of the bad setup itself.
- Observations 1 (raw tool output before the `error:` line; a folder-shaped leftover stops every run) and 3 (no
  `sleep`: the budget is not kept, stderr repeats): into the same fix item. Observation 2 (a changed number cell in a
  roll-up is accepted): accepted as documented behaviour, the comparison checks the roll-up's form, not its numbers
  against `tasks.csv`; the docs say so in the fix item. The signal wording in `metrics-format.md`: fixed there too.
- The apply plan marks only `collect-metrics.sh` as code-running, not the sourced `metrics/*.sh` (no shebang): saved as
  proposal `sourced-scripts-risk-mark` for ctxm; the owner's review of the collector at the RC lists every script file.

## 4B's choices (foundation-worker `REQ-010-4B-two-versions`, f2c8a888 + b5994be2)
- `flatten_at` built in 4B though the item does not list it: accepted; 4F and 5A name "4B's core function" and 5A
  has no core scope.
- The lineage lists each template once by name while walking every layer: accepted; listing a template twice needs a
  version on `Ancestor`, an API contract change that is 5A's.
- Proposals placed: `UnknownVersion { linked_from: None }` as not-found in the API → 5A; top-level per-template pins
  beside `Walk::include_reference` → 4D. 4B's `Docs:` lines (behaviours.md line 26; glossary "layer", "clash") → W3.

## 5T's points (foundation-worker `REQ-012-5T-browser-drivers-look`, b684e805)
- The kill check removes the `/tmp/ctxm-browser-XXXXXX` folder its own browser was given, guarded by form: not a new
  write operation, the same delete `stopBrowser` already does, limited to the folder it created. Accepted.
- The worker removed 5 folders its own KILL probe left (by exact name, all created 23:18:13). Main checked: the
  owner's 30 folders of 2026-11-22 are all still there; one of 2026-11-27 (`ctxm-browser-I6loIe`) is left.
- Edits outside the listed scope (`scripts/tsconfig.json`, `scripts/tsconfig.in-page.json`, `docs/scripts.md`):
  accepted, named in 2H's note and the shared doc.
- Changed existing tests: the refusal checks made to assert their kind (tightened), and `listeners.test.mjs`
  making its socket folder in `/tmp` (a socket path is limited to 108 bytes): accepted.
- Web-ui rule 12 read as "neither the page nor `main` scrolls sideways", a box that scrolls on purpose allowed:
  accepted.
- Proposals: the `script-checks.sh:3` comment → 5S; porting the remaining archive checks → T-5's needs, kept as a
  proposal (`browser-archive-checks-left`). `Docs:` lines → W3.
- 4B inspection r1: 1 blocking (the remedy can claim a removal that does not happen), 4 nits → fix round 1
  (problem-solver). Proposal "group the clash lines per pair of pins" (owner feel, delegated): decided yes, for 4G/4H:
  one line per pair of pins naming its entries' count, the entries under it, so a plan with many shared entries stays
  readable; the owner judges the feel at RC acceptance. T-4 caselist saved.
- 5T inspection r1: 0 blocking, 7 nits; reviewer PASS. Merged. All seven nits and both proposals go to 5S
  (scripts follow-ups, boundary yes), where nit 4 (saved tests of the two new guards at their call sites, "refused,
  nothing removed") and nit 1 (the token checked in every history entry, with a seeded break) are required, not
  optional (network-security rule 13). T-5 caselist saved.

## AD-B7's choices (standard-worker `AD-REQ-009-B7-library-followups`, 8977fb5 + 814455e)
- The 16 MiB cap on `tasks.csv` and `counted.csv`: accepted (network-security rule 1; a refusal that writes
  nothing). Raising it against a real project's size later: kept as a note for AD-C6.
- The "last rename" test's expected count 4 → 6: accepted; the old value tested the record's rename, the new stops
  the last one (a test made truer, not looser).
- The hidden-character lint refusing zero-width, separator and BOM ranges beyond "control and bidi": accepted.
- Proposal "cap `start` and the roll-up files before they are read": placed in `AD-REQ-009-TB-fixes` (same area,
  next writer there).
- AD-B7 inspection r1: 1 blocking, 11 nits; reviewer PASS. Finding 1 (empty-file refusal now refuses runs that used
  to pass): decided, narrow it to the case refused before (an empty file whose partner is full), as the item says no
  passing run changes; the size cap stays as ruled. Finding 5 (foreign `.new.<digits>` now left alone): accepted, it
  writes less. The inspector's two proposals (tag characters and variation selectors; hidden characters in file
  names) are inside `library-hidden-characters-lint` and tighten it: taken into the fix round.
- 4B fix r1: "linked later" kept for templates the caller lists directly (ADR-022 §1 reads a list as linked in order); the owner judges the wording at RC acceptance. W3: the glossary note "layer" vs "own layer".
- 4B inspection r2: 1 blocking (the remedy is still false when the linker itself is reached twice, or reached from
  inside a release), 1 nit. Decided, so the rule stops depending on the shape: a remedy is named only when the whole
  request, flattened again with the candidate release read in place of the linker at every place the project can
  change (a template the caller lists, or one reached without a version), leaves no layer of the older version; a
  linker reached from inside a release is not changeable, so no remedy is named. A false "would remove" is worse
  than none. Fix round 2; inspector round 3 is the item's last.

## 5S's points (standard-worker `REQ-012-5S-script-followups`, 984835c9)
- `flake.nix` edited only to drop an unused `lib` argument, `flake.lock` unchanged: accepted (no tool change, nix
  rule 3 not touched). The `timeout` stand-in's inner wait changed from `sleep 2` to `read -t 2`, same delay: accepted.
- No saved test for the wait after KILL and for `tabStops`' closed round (no way to make them fail reliably / no page
  double): accepted, recorded in `limits.md` by W3. Proposal "drivers name the count of entries read" → W3's sorting
  (kept as `browser-tour-entry-count`). `Docs:` lines → W3.
- AD-B7 inspection r2: 0 blocking, 3 nits; merged. Nit 1 is a loosened check (the comparison no longer refuses a
  foreign `*.old.<digits>` in `ctxm/metrics/`): decided, accept it. The comparison reads only the collector's own
  files, so a foreign name is never read, and it now matches the collector's rule; an own kept file still refuses.
  Nits 2-3 (skip read back by grep; the summary's skip words untested) and the README `Docs:` line →
  `AD-REQ-009-TB-fixes`.
- AD-B7 merged in the library (b346859, 2 rounds). AD-A8 may start (its other conditions met).
- 5S inspection r1: 0 blocking, 6 nits; reviewer PASS. Not merged yet: nit 1 shows the "refused, nothing removed"
  half main made required (5T nit 4) cannot fail, and nit 2 can KILL an unrelated process whose number was reused
  (ctxm-project rule 4). Both are required in a fix round; nits 3-6 and the proposal (a control that every `named`
  line has a `flakehash` line) inside it too. T-5 caselist saved.

## 4C's points (standard-worker `REQ-010-4C-update-pins`, 25eb4fc1)
- The changed existing test (`releases_reach_readers.rs`, update half now compares the planned files, not the plan
  id): accepted. REQ-010 §2.6 (approved) reverses "one commit per project", so with a release the lock and the plan id
  must differ; the files planned are the part that must stay the same, and that is what it now asserts.
- The new word `downgrade` is in the core only; no adapter emits it yet. 4E must add it to `docs/cli.md`,
  `openapi.yaml` and the comparing test in the same change that first shows it (multi-component rule 9).
- Edits to the CLI `Planner` and the API's `incoming` (4A nit 3, placed here): accepted.
- The version-pins rule's source "4A inspection, main": confirmed (main's decision on 4A's nit 2).
- 4C inspection r1: 1 blocking (a moving template's recorded version pin is never checked, so a moved tag is followed
  and a deleted one moves silently), 7 nits; reviewer PASS. Fix round 1. Main's rulings for it:
  - Finding 1: every recorded version pin is checked against its release before any template moves, moving ones
    included; a moved or deleted release refuses the update, naming both commits, nothing written (4A's abuse case,
    REQ-010 §3).
  - Nit 2 (a never-released template pinned on purpose to an older commit moves to the head on `ctxm update`): kept
    as built. `ctxm update` means every template to its latest (§2.6); a pin the owner wants kept is kept by updating
    the others by name (`update <template>`). The docs say so; the owner judges at RC acceptance.
  - Nit 5 (`getIncoming`'s `toCommit` changed meaning, `openapi.yaml` text stale): fixed in this round, with the
    contract versioned per multi-component rule 10.
  - The inspector's proposal (a template listed at a version released at the opened commit reads `Now`, a link to
    the same version reads the release, so one version can become two layers and a false clash): fixed in this
    round, since 4C's `listed_at` makes it; with a test.
  - Nits 3, 4, 6, 7, 8 and the three `Docs:` lines on pages 4C covers: in this round. T-4 caselist saved.

## AD-REQ-009-TB-fixes's points (problem-solver, aa9b44d)
- Defect 2's fix leaves out (never writes) the runs and parts under a bad setup that a later commit fixed, counted on
  stderr: accepted; the collector cannot read their setup, and the bad setup is still refused until it is fixed.
- A folder named like a dead collector's new file now passes and is left untouched: accepted as the documented rule
  for foreign names (not a loosened check: the collector never makes folders there, and its own working name still
  refuses).
- New sourced file `metrics/places.sh` (and `project.sh`'s move): on the owner's RC list of collector files.
- Proposal "escape the paths in the remaining raw tool lines": placed in AD-A8 (next writer in the collector area).
- T-B fixes inspection r1: 1 blocking (the write check refuses a collection with nothing to write in a read-only metrics folder, which passed before), 4 nits; reviewer PASS. Decided: the write check runs only when the collection writes something; that run passes again, tested. Nits 2-5 in the same fix round.
- 4C fix r1 (ff4c2d0f): the changed fixture in `unapply/tests/taking_out/pins.rs` (a release whose content differed
  from the library at the same commit, a state a real library cannot have) accepted; its assertions are unchanged.
  Contract 0.6.0 → 0.7.0 (minor, `toCommit`'s meaning described, no field changed): accepted; 5A joins this bump
  instead of making a second one. Proposals: a server contract test of `getIncoming` refusing a moved/gone release →
  5A; one layer for a commit pin at the opened commit and a version released there → 4G, before it calls
  `clashes()` with `listed_at`'s output. 4C's `Docs:` lines on CLI pages and `IncomingScreen.svelte` → 4E and W3.
- T-B fixes merged after inspection r2 (0 blocking, 2 nits → AD-A8); retest at AD-T-C.
- 4C merged (479965b8, 2 rounds). T-B fixes merged in the library (c44bbf6, 2 rounds).
- 5U: reviewer PASS (1 nit), inspector 0 blocking, 6 nits; merged. Process gap the inspector found: `Docs:` lines on
  `docs/` files were sent to librarian batches, but the librarian writes only `wiki/`. Decided: one problem-solver
  item `v0.8-docs-files-followups` before the final test collects every `docs/` line agents raised since W2 (5U's
  `docs/scripts.md:16` among them) and fixes them; W3 keeps the `wiki/` lines. 5U's nits 1-5 and its proposal go to
  that item's scripts part if small, else proposals.

## AD-A8's points (standard-worker `AD-REQ-009-A8-collector-0-8-lock`, 44fc6a0)
- The per-template version goes into the existing `templates` field (`name@version@commit`), not a new column:
  accepted. Q-O10 is met (the fingerprint names each template's version and commit), a commit pin keeps the old form
  so older lines still compare, and the roll-ups and the comparison stay unchanged.
- The fixture `later-lock-format.json` 7 → 9 and its expected words ("versions 6 to 8"): accepted, the test still
  guards "the next unknown format".
- Proposals: wrap `mv`'s failure words → proposal `collector-mv-escaped`; the version-pin commit rule already matches
  the Rust side (40 digits beside a version, 4-40 for a commit pin), nothing to do.

## 4D's judgement calls (standard-worker `REQ-010-4D-apply-draft-pins`, 82c93fb5)
1. `start_draft` keeping only version pins: not taken. A started draft keeps every pin the project holds, commit pins
   included: applying a draft must not move a template the owner pinned on purpose (A1.4); `ctxm update` is the one
   command that moves pins (4C ruling). The two existing tests that broke (`a_preview_writes_nothing`, the
   conflict-marks test) start at C1 and preview at C2 with a store double that cannot open C1, a state a real git
   library never has: their double gets C1 (fixture made true, assertions unchanged). Sent back to the worker before
   review.
2. "Library changed since" per template, counting only unpinned templates: accepted.
3. Not building a new start beside `Walk::include_reference` (`Listed` + `listed_at` already do it): accepted.
- Edits outside the scope line (`update/**`, `history/{mod,validate}.rs`, `library/tests.rs`): accepted, the plan note
  needs them. Proposals (retire the pin-less apply entry points; `draft add`/`remove` handle pins) → 4F.
- 4D: `a_conflicts_markers_and_the_owners_side_are_marked_as_in_the_file` assumed a started draft moves a commit-pinned template; under the ruling it does not. Decided: keep the test's concept (conflict marks in a draft preview) and give it a move the new rule allows: the test sets the draft's pin for `game-code` to C2 itself (as `draft add` at a newer pin will) before previewing. Its assertions stay.
- 4D: `api_preview_equals_draft_show` (e2e, from 0.7) expects `libraryChanged: true` for a draft whose templates are all commit-pinned. Decided option (a): the 4D item itself makes the notice per template (approved REQ-010, D8), so a draft whose templates are all pinned has no library change; the test's concept (the API's preview equals `draft show`) stays, and it now expects `false` from both and asserts they agree. The worker edits it in 4D, the change named in its submission. Option (b) rejected: a notice that says the plan is made at the current commit would be untrue for pinned templates.
- AD-A8 inspection r1: 2 blocking, 7 nits; reviewer PASS. Fix round 1. Main's rulings:
  - Finding 1: the collector does not parse full TOML; it fails closed. Any line inside a `[[templates]]` table that is
    not blank, a full-line comment, or exactly one of the recognised `name`/`source`/`version`/`commit` forms refuses
    the setup; any table header other than the exact recognised ones refuses it too. Never skip a line silently.
  - Finding 2: the version grammar matches `Version::parse` exactly (u32 numbers, no leading zero, no `.lock` suffix,
    the length limit); the test that lists `1234567.1` as bad is corrected to ctxm's verdict.
  - Nit 6: where the collector reads more loosely than ctxm (a doubled top-level `version`, a template without
    `source`, the format 6/7 commit rule), it follows ctxm's verdict or refuses. Nits 3-5, 7-9 in the round.
  - Proposal "one shared list of version and commit strings with ctxm's verdict, read by both repositories' tests":
    kept as `shared-pin-vectors` (crosses two repositories, after 0.8).
- 4D review r1: PASS, 1 nit (the CLI still calls the pin-less `plan_applying`, so draft pins are honoured only in
  core until 4F): already 4F's (plan note). The reviewer's scratch `git add -A` committed the owner's untracked
  `.codex/`, `AGENTS.md`, `reports/`, `research_notes/` in the main checkout (c66d2deb, never pushed); it reset to
  7b0bb7d0 itself. Main checked: HEAD = origin/main = 7b0bb7d0, the same four paths untracked, nothing lost. For the
  RC report: reviewers' probes run in their own folders only (a lesson in progress.md).

## 5A's decisions (foundation-worker `REQ-010-5A-api-versions`, 8990236c)
- Contract stays 0.7.0 with a new operation and a required `version` field on `Template`/`Flattened`: accepted; 0.7.0
  is this release's unreleased bump (4C), so 5A's additions join it (rule 10 counts released versions).
- Read-only authority (version reads; writes refuse `version` and a `readAt` from a versioned read): accepted.
- `previewTemplate` at a version looks the release up twice (a tag moved between them could mismatch): accepted for
  0.8 (tags never move, §3; a moved one is refused elsewhere); proposal "flatten_at returns the release" → 4J.
- Proposals: one shared moved/gone-release fixture in `tests/e2e/src/lock_pins.rs` → 4J (with the e2e nits there);
  a web client test for `listTemplateVersions` and its refusals → 5B. `Docs:` lines → W3, `docs/web-ui.md` →
  `v0.8-docs-files-followups`.
- 4D inspection r1: 2 blocking, 8 nits; reviewer PASS (1 nit). Fix round 1. Main's rulings:
  - Finding 1: a name the library holds neither as a template nor as a release is `UnknownTemplate`, checked before
    "never released"; `UpdateTo::Version` on it too. Tested.
  - Finding 2: `draft.toml` moves to format 2 for pins, written only when the draft holds a pin (as the lock writes
    its new format only when needed); formats 1 and 2 are read; an older ctxm then reports a newer format.
  - Nit 3: `Draft.commit` is the library commit the draft was made at (the request's), not a template's pin.
  - Nit 4 (an all-pinned draft's `--yes` refused after a library commit with no reason): keep failing closed; 4F gives
    the refusal its reason. Placed in 4F.
  - Nits 5-8 in the round; nit 9: `UpdateRequest::as_apply` stays (the 4F note corrected). Nit 10 and the contract
    text of `libraryChanged` → W3 and 5B (5A holds the contract now).
  - Run the `cli_draft*` and `cli_apply_draft*` e2e tests too, and report whether `scripts/check.sh` runs the e2e
    tier (the reviewer says it did not run `m07_3`; W2's `tiers.md` says the Rust e2e tests are in the minimal tier).
- 5A: inspector 0 blocking, 8 nits; reviewer PASS (1 nit, the refusal echoes the escaped input, as `invalid-name`
  does: accepted, escaped and only to the caller). Merged. Placed: nit 4 and its proposal (`getFragment` takes and
  ignores `version=`) → 5B, required before 5B links fragments from an earlier version's page; nits 1-3, 8 and the
  `open_release` proposal → 4J (core) and 5B (server side); nits 5-6 and the regex/`Version::parse` shared test → 5B;
  `Docs:` lines → W3. 4D's server jobs (map the new `ApplyError`/`DraftError` variants; show
  `DraftPreview.changed_templates`) → 5B, since 5A was cut before 4D.
- AD-A8 inspection r2: 1 blocking (the triple-quote refusal catches locks ctxm writes for any value with a line
  break, and never clears), 3 nits. Main's rulings for fix round 2 (inspector round 3 is the last):
  - Finding 1: the collector reads ctxm's multi-line strings where ctxm writes them. In a table it does not read
    (`[values]`, `[defaults]`, `[[files]]`), a value that opens a `"""` or `'''` string is skipped up to its closing
    delimiter, and nothing inside it is read as a header or key. A multi-line string at the top level or in
    `[[templates]]`, or one never closed, is refused. One-line strings holding a triple quote in those tables are
    read as one value.
  - Nit 2: `files = []` before the tables is read. Nit 4: the template name follows ctxm's name check
    (`check_relative`/`check_storable`). Nit 3: a CRLF lock gets a test.
  - Tests use locks written by the real `ctxm` binary for these forms (a value with a line break, a path with quotes,
    a history with no files), besides the hand-built ones. The `shared-pin-vectors` proposal gains them.
- 4D fix r1 (7f348fe3): accepted the nit-8 alternative (no invariant on `Draft.pins`; a pin of an unlisted template
  counts for nothing, `listed_pins()` is what is read). Changed expected values: `draft/tests/start.rs` (C1 → the
  library's commit, ruled by nit 3) and the newer-format test input 2 → 3 (format 2 is now read): accepted. The tier
  question is settled: `scripts/check.sh` runs the Rust e2e tests (`cargo test --workspace`); `tiers.md` is right.
  Proposal: `scripts/test.sh` runs one crate or test binary → `test-script-filter`.

## 4E's points (standard-worker `REQ-010-4E-cli-update`, 8c5bc922)
- The `mark` porcelain record for `downgrade` names the template in its path field: accepted (documented).
- No test compares the fixed words across core, contract and clients (multi-component rule 9 asks for one): decided,
  5B adds it (core `words.rs`, `openapi.yaml` enums, the web types; at least the mark words), together with adding
  `downgrade` to the web `Mark` type. Sent to 5B.
- "Updated template … to commit <c>" for a version pin: kept as built for 0.8; the owner judges the wording at RC.
- 4E inspection r1: 2 blocking, 10 nits; reviewer PASS (1 nit). Fix round 1. Main's rulings:
  - Finding 1: in a scoped update the porcelain records name the same templates as the human lines (`up-to-date`
    and `applied` for the named template only); `docs/cli.md`'s rows say so. One plan, one answer (cli rule 4).
  - Finding 2, re-ruling the 4C line: `downgrade` is not a file mark, and no API reply sends it, so it comes out of
    the contract's `Mark` enum. It crosses only the CLI's porcelain boundary today, where `docs/cli.md` lists it. When
    an API reply carries it, it enters the contract as a template mark of its own. 5B adds no `downgrade` to the web
    `Mark` type; its words test compares each boundary's own words (sent to 5B).
  - Nits 3-12 in the round (read the arguments before opening the library; doc comments; the 4-parameter function;
    file size; indexing; a test that a plain update prints no pin line; the not-applied check where the core maps it;
    stronger expected texts; the shared e2e runner in `tests/e2e/src/expected_runs.rs`).
- AD-A8 fix r2 (05b8c91): multi-line strings in tables not read are skipped whole; `files = []` read; names the
  fingerprint cannot hold (`_`, a leading `.`, `+`, `@`, space) are refused with their own message, though ctxm accepts
  some. Accepted for 0.8: the collector fails closed on a name it cannot record; widening `tasks.csv` is a format
  change, kept as proposal `collector-template-name-underscore`. Inspector round 3, the last, on the fix.
- AD-A8 inspection r3 (last round): 0 blocking, 4 nits. Merged in the library (b6a9e6c, check 0). Nits 1-2 are
  untested guards against a smuggled template (network-security rule 13: a boundary rule without its abuse test is
  not done), nit 3 a missing size cap (rule 1), nit 4 untested refusal branches. Main places all 4 as a follow-up item
  `AD-REQ-009-A8-followups` (problem-solver, library), done before AD-T-C, rather than a fourth round on the merged
  item. Nit 3: cap template names at 255 bytes in the collector (fail closed, its own message), documented in
  `docs/metrics-format.md`.
- 5B submitted (0942d03a). Main accepts: the words test covers the marks only (the other enums kept as proposal
  `api-enum-words-tests`); the shared version-grammar list instead of a `regex` dev-dependency (no new dependency);
  `routes.ts` at about 206 lines under the hard limit (inspector to judge the split).
- 4E inspection r2: 0 blocking, 3 nits; main checked `openapi.yaml` has no diff against 270227db. Merged (40190dbe,
  2 rounds, check and audit 0). The 3 nits go to 4F's notes (same crate, next item).
- 5B r1: reviewer FAIL (routes.ts 206 lines, no reason), inspector 2 blocking + 12 nits. Main's rulings for fix r1:
  - Inspector 1: the words unit test moves to `words/tests.rs` (project rule 3).
  - Inspector 2: the page names the version it shows and its read-only state in its own words, from
    `Template.version`, outside the selector, so a loading or failed versions list still says it; a way back to the
    latest stays (a link "Show the latest"); a test for a failed versions list on an earlier version.
  - Reviewer 1 / inspector 5: split `routes.ts` by its two reasons (the address grammar; the lookup against the
    server), as `routes-history.ts` was split.
  - Nit 3: the test makes a variant missing from `ALL` fail the build or the test (an exhaustive match that maps each
    variant to its place in `ALL`), without a second hand list.
  - Nit 4: the web words are read from the whole `Mark` declaration, however it wraps, quoted words only.
  - Nit 7: "Compose a template" stays on an earlier version (it writes no part of this template); the test's two
    concepts become two tests.
  - Nit 8: the badge appears only once the server returned the template at that version; for a refused version the
    selector shows a selected option worded "Version not found" beside Latest and the releases, never a blank.
  - Nit 14 (feel): the badge reads "Released version, read-only" — true of every release, the newest included. On the
    RC feel list.
  - Nits 6, 9-13: fixed as the inspector wrote them; nit 9: every new test carries its `catches:` line; nit 13: a test
    that a version outside the grammar arriving by address shows the server's `invalid-version` and no badge.
  - The wiki lines: `server/template-versions/README.md` (the repository is opened first), `screens/template-versions.md`
    lines 9-10. `docs/web-ui.md` stays with `v0.8-docs-files-followups`.
- A8-followups: reviewer PASS, inspector 0 blocking, 3 nits (cosmetic: a paragraph's wrap, two comments, a `catches:`
  word). Merged in the library (467bd66, check 0, 1 round); the nits and the lock-size proposal kept in
  `ctxm/proposals/a8-followups-nits.md` for the next library batch.
- 4G starts now, while 5B's fix round still edits `crates/core/src/words.rs` (moving its test to `words/tests.rs`).
  Both scopes name that file; the rest is disjoint (5B: web, server; 4G: `core/src/status/**`). Accepted rather than
  holding the slot: 4G leaves `words.rs` until main says 5B merged, then merges main into its branch before adding
  its words.
- 4G stopped before code: `clashes()` takes names only and reads every template now; the plan's notes assumed it took
  `Listed`. Main decides within REQ-010 (the clash warning at the project's pins is in the set): option (a), 4G's scope
  widens to `crates/core/src/library/clash.rs`, `clash/**`, `library/flatten.rs` (only `walk_list`/`layers_replacing`
  and what carries `Listed` to them) and `wiki/pages/core/library/versions/two-versions/**` (split first, 599 of 600
  words). `clashes_listed(library, &[Listed])`, with `clashes` calling it through `Listed::now`, so no existing caller
  changes behaviour; the remedy trial carries `Listed`. The one-layer case is built in `status/` with
  `ReadFrom::Commit(opened)`; `update/pinned.rs` stays as it is. Reason: core is 4G's turn under the crate rule, so a
  separate item would only add a hand-over.
- 4F stopped (WIP 83c8dc5e): with D7 in the CLI, 259 existing e2e tests in 45 binaries fail, because their fixtures
  apply templates they never release. Main decides: D7 stays (the owner's 2026-11-20 f: "a project uses it only
  through a commit pin"). Option 1, inside 4F: its scope widens to `tests/e2e/src/**` and the setup lines of the
  failing tests (CLI e2e, `server_*`, the server's contract fixtures). One named helper in `tests/e2e/src/` applies or
  drafts an unreleased fixture template with `--commit` at the library's head, which is what those tests meant before
  (the template at the current commit). Only setup changes: no expected value, assertion or refusal is edited; a test
  whose meaning was "apply with no pin" is reported to main, not rewritten. The fixtures cannot change before 4F (the
  flag does not exist yet), so they land in 4F's branch. Server test files 5B also touches (`contract/words.rs`,
  `draft_pins.rs`) are left alone; 4F merges main after 5B merges.
- 5B r2: reviewer PASS, inspector 0 blocking, 1 nit (`words/tests.rs` does not check that `ALL`'s entries are
  distinct). Merged (22f8b1ac, 2 rounds, check and audit 0). The nit goes to 4G, which edits `words.rs` next.
- 4F submitted (6d9c3739, main merged as 562ba024). Main accepts the three `follow_the_library` setups
  (`cli_apply_draft_refusals.rs`, the server's `drafts.rs` `previewed()`, `cli_draft.rs`): those tests are about a
  template that follows the library, which a draft without its pin is (as drafts before pins were); keeping their
  meaning is the setup-only rule. The `unreleased_at_head` helper applies only when the library holds the template and
  no release of it; `ApplySandbox::exact()` keeps the refusal visible.
- 4G submitted. Main confirms its interpretations: (1) "a newer version of a linked template" is `LinksOlder`, a
  versioned link below the latest; a versionless link follows its linker's pin and is not warned; (2) a commit pin
  names no version, so it gets no `NewerVersion`; (3) an abbreviated commit pin is a separate layer from a release at
  the same commit only if one can reach the lock: the inspector checks whether apply, draft and update always store
  the full id; if any can store an abbreviated one, it is a finding (layers compare full ids); (4) the words reach
  `docs/cli.md` and the contract in 4H (note added to the plan).
- 4G r1: reviewer PASS; inspector 1 blocking, 10 nits. Rulings for fix r1:
  - Finding 1: the remedy trial replaces a template the project lists too (REQ-010 d; 4B r2 ruling; `clash.md:13`).
    Scope widens to `crates/core/src/library/flatten/walk.rs` and `walk/located.rs`. A test asserts `removed_by` names
    `python@1.1` in the item's own case, and one that no remedy is named when every newer release links the older
    version again. `clashes` callers keep their behaviour (a top-level `Now` template has no release); a test says so.
  - Nits 2-8, 10, 11: fixed as written (nit 2: tests for a moved and a gone pin refused with `Pin`; nit 3: a test of
    the older-links order and dedup).
  - Nit 9 and the proposal (one builder of a project's `Listed` from its pins, full ids as the store resolves them):
    not in 4G. Placed as an item note on 4J (core tidy, the next core item), with the hand-edited abbreviated or
    uppercase commit pin it would fix. For 0.8 until 4J: a hand-edited short pin can read as a second layer; no write
    path stores one (inspector checked).
- 4F r1: reviewer PASS; inspector 3 blocking, 14 nits. Rulings for fix r1:
  - Finding 1: the empty-list invariant is `expect("<why>")` at every site (`update.rs`, `update/planner.rs`,
    `pin_lines.rs`, `review.rs`), never an index (rust rule 5).
  - Finding 2: abuse tests for a valid `--commit` with a name the library lacks, a case variant, and a template
    absent at that commit, for `apply` and `draft add`, nothing written; the apply path's refusal goes through
    `Named::refused` (the `@` hint, "nothing was written").
  - Finding 3: `docs/cli.md` 91, 95-97, 361 say each template is planned at its pin, and 103-106 give the all-pinned
    `--yes` reason.
  - Nits: 4 one source for the pin (read it from the plan); 5 `at_sign_hint` and `Named` move to one module under
    `commands/` both use; 6 one formatter for a pin in human text, written `coding@2.0` / `nix (commit <c>)`
    everywhere; 7 the draft's heading and written line name pins as the template apply does (feel item for RC);
    8 the test checks `draft.toml` holds no `[pins.coding]` after remove; 9 `follow_the_library` asserts it found the
    pin and writes format 1 when no pins are left; 10 and the third proposal: `expected_runs::refused`,
    `refused_despite_yes` and the show test also snapshot the sandbox library, and a successful `show` is checked too;
    11 use `expected_runs`, add `coding/../nix` and `../x` as a commit to the draft list; 12 a test of the pinned
    draft's porcelain order; 15 the wiki pages; 16 two tests; 17 wrap the long lines.
  - Nits 13, 14 and the first two proposals (the draft pin check into a core `draft` function; retire or make
    crate-private the pin-less `plan_apply`/`plan_applying`): core, 4G's turn, so they go to 4J's notes.
  - Case "a 0.7 draft without pins holding a never-released template": accepted. Applying it records a commit pin at
    the current commit, the review names it, and the normal question confirms it: that is "only through a commit
    pin" (f). T-4 checks the review says so.
- 4G r2: inspector 0 blocking, 2 nits (the no-remedy test never reaches the trial; a test page line). Merged
  (a2f80c45, 2 rounds, check and audit 0). Both nits go to 4J's notes (core, next).
- 4J starts now beside 4F's fix round. Its notes reach into 4F's files (`docs/cli.md`, `crates/cli/src/commands/draft/
  pinned.rs`, the CLI callers of `plan_apply`). 4J does its core parts first and touches those only after main says
  4F merged, then merges main into its branch. Its scope widens to what the notes name: `update/pinned.rs`,
  `status/versions/**`, `apply/mod.rs`, `draft/**` (core), the CLI's `draft/pinned.rs` and the tests of each.
- 4F fix r1 (d7c3a4db). Main confirms the interpretation: the template apply's heading and written line keep
  `named_at_pin` (the commit is printed beside the name already, so the shared formatter would say it twice). The
  changed expected value at `cli_apply_pins.rs:78` is the ruled format, not a weakening. The proposal to deny
  `clippy::indexing_slicing` crate-wide goes to 4L (cli tidy) as a note.
- 4F r2: inspector 0 blocking, 5 nits. Merged (e5a8ca45, 2 rounds, check and audit 0). The 5 nits and the proposal
  (one CLI function for an apply-family planning error, the note once after the core's text, multi-line too) go to
  4H's notes where they touch `named.rs`'s refusal (nits 1-2, the proposal), the rest to 4L (cli tidy).
- 4H submitted (4b20ec39). Main confirms: (1) the library fallback: status is read-only and lists files whatever the
  library's state; with no library, or one that cannot read the pins, it gives no version facts and says so in a
  `note:` (no library: silent, as other read commands); a moved or gone version pin is refused, exit 1, as 4C's check
  requires; (2) the `applied` record's trailing version field, present only for a version pin, so 0.7 readers of a
  commit pin's record see what they saw (cli rule 4: a trailing field is how a record grows); (3) the files outside
  the scope line (`commands.rs`, `status/versions.rs`, `cli_apply.rs:74` `.skip(2)`) and the added expectations in
  `cli_several_templates_status.rs`, for the inspector to read as setup or new expectations, not weakenings. The
  moved-release refusal is to be tested through the binary as well (an inspector point if it says so).
- 4J report 1 (0038eff1, "done in part"). Main decides:
  1. `plan_apply`/`plan_applying` crate-private with the reason line: accepted for 0.8. Moving the ~12 core test files
     to `plan_applying_to` and deleting the four goes to 4N (core, after 4K) as a note.
  2. Plans still read a commit pin at the opened commit as `Now` (202 core tests apply at commits the store does not
     hold). Accepted for 0.8 as a known limit, listed in the RC report: in a plan only, a commit pin at the opened
     commit beside a link to a version released at that commit can read as two layers. Status is right. Proposal
     `plans-read-opened-commit-as-commit` keeps the fix (fixtures that hold their commits).
  3-4. `flatten_at` returning its release, one release listing path in the server, and the server's
     `incoming_pins.rs` on the shared `lock_pins` fixtures go to 4K (it crosses core, library and server) as a note.
  5. The core 2C notes (the 4A placement: `unapply/remaining.rs` keeping `[defaults]`, the `OwnPartUnrendered`
     advice, `plan_files` at 27 lines, the test nits in core) stay in 4J: it checks which are done and does the rest;
     the e2e parts were 4M's.
  6. The plan's read line is main's file; main fixes it.
  Also in 4J before it submits: the wiki lines its own moves made wrong (its `Docs:` lines: `covers:` paths, the
  `Fingerprint` path, the D1 and `DefaultLeaves` advice, `NeedsVersion`), and a full `scripts/check.sh` on the
  last commit.
- 4H r1: reviewer PASS; inspector 3 blocking, 11 nits. Rulings for fix r1:
  - Finding 1: a library location that cannot be resolved (no home, a config that cannot be read, a relative path)
    leaves the facts out with a `note:` saying why; the files are listed and the exit code is as before. A test
    through the binary with no home and no `CTXM_LIBRARY` on a conflicted project: exit 2.
  - Finding 2: only `Pin(Moved | Gone)` is refused; every other library error, `Pin(Library(_))` included, gives the
    `note:`.
  - Finding 3: binary tests of the moved and the gone version pin in `status`, human and `--porcelain`, through
    `expected_runs::refused` (project and library unchanged).
  - Nits 4-13: fixed as written (5: the note is written by a function named for writing it, the query returns only a
    value; 10: scope widens to `crates/cli/src/cli.rs` for `status --help`). Nit 14 (one invalid template drops every
    template's facts) is a feel item for RC.
  - Proposals: `named_at_pin` into the shared module goes to 4L; the trailing version on `up-to-date`/`unapplied` is
    a new request, not 0.8 (kept as a proposal, listed in the RC report); the clash warning in plan reviews is
    REQ-010 d and acceptance "two versions write one entry" ("when the project is planned … a warning names the
    entry"), owned by no item: `planner` adds the item (replan).
- 4J report 2 (f0f06934): the rest placed in 4N/4K notes; inspector ∥ reviewer r1 on 4J.
- Replan after 4H r1 (planner, `ctxm/tmp/REQ-010-plan/replan-4H.md`): items 4P (core), 4Q (cli), 4R (server,
  contract, web client; foundation, boundary yes), 5V (web screens) for REQ-010 d in every plan; 4K after 4P/4Q/4R;
  4L beside 4P; T-4 and T-5 wait for them. Main's answers appended to the plan: `unapply --template` is in;
  `diff --incoming` is out; a remedy-trial failure gives a note, not a refusal; 4P keys a layer read now at the
  opened commit as that commit, closing the known limit for warnings. The behaviour `use-two-versions` now spans
  core, cli, server and web (recorded for the librarian's map). Proposals `project-status-version-facts-api` and
  `show-template-clash-warning` are new requests after 0.8 (RC report).
- 4H fix r1 (3f0f9c91). Main: the redundant `assert!(porcelain.contains("\tlocal\t"))` stays (it is harmless and
  removing a check is refused by the guard; not worth an exception). Finding 3's tests pass on 4b20ec39 because the
  refusal already worked; accepted (the finding was the missing test). The binary test of a `clash` record with a
  non-empty remedy goes to 4Q, which moves the two-versions fixture into `tests/e2e/src/`.
- 4J r1: reviewer PASS; inspector 2 blocking, 15 nits. Rulings for fix r1:
  - Finding 1: `defaults_of` reads the leaving template at its own pin (the lock's pin for it), not at the opened
    commit; a core test with two templates at different pins where the default differs.
  - Finding 2: `docs/cli.md` unapply advice paragraph made non-conditional, as the named nit asks.
  - Nits 3-17 fixed as written, with these choices: 5 the doc comments say what plans do (a full pin of the opened
    commit reads `Now`; behaviour stays, main's limit 2); 6 the test compares the layer keys, or is renamed to what it
    checks; 7 the "already in the draft" refusal moves into `Draft::add_template` (a `Result`), and
    `remove_template` splits into a query and a command; 9 the doc line comes back with a one-line limit reason or a
    split; 10 the old read order comes back and `original.rs` uses `read_inputs_without_own`; 13 `toml_string` gets
    its own module. The inspector's `Docs:` lines on pages in 4J's scope or made wrong by 4J's moves are fixed too.
  - Proposals: "inline `Named::chosen_pin`" is taken out of 4L's notes (4J removed it); `check_replaced_template`'s
    formatted `Unreadable` into a named variant goes to 4N.
- 4H r2: inspector 0 blocking, 3 nits. Merged (c3237105, 2 rounds, check and audit 0). Nits 1-3 go to 4L (the shared
  `Output` note replaces the three copies; the `status` row of `docs/cli.md:14` names exit 1; porcelain and snapshot
  checks of the note cases). The `ProjectVersionsError::Pin` doc goes to 4P. A porcelain record saying the facts were
  left out is a new request after 0.8 (proposal `status-facts-left-out-record`).
- 4J fix r1 (6c12cfaa). Main accepts the one edge case nit 4 changed: the author checks skip a listed file the store
  cannot then read, as the release plan already did (no store does that; one rule for both). The `LayerKey` access
  for tests goes to 4P as a note.
- 4L submitted. Main accepts the one behaviour change (a multi-line planning error puts "nothing was written" on its
  own line) and the parts left (`Show`, `Resolve`, `Serve` keep one inline field each; `per-command-exit-codes` was
  optional). Its three proposals go to 4Q's notes (cli and `tests/e2e/src`, next there). 4L carries a boundary part
  (the `--yes` text echoed): the inspector does not skip it.
- (17:52) The Opus rule for inspector and foundation-worker runs until 18:00 (owner). Dispatches before 18:00 use Opus
  and finish so; from 18:00 they run on their files' models.
- 4J r2: inspector 0 blocking, 4 nits. Merged (8adfebef, 2 rounds, check and audit 0). The 4 nits, the `covers:` line
  of `own-layer-defaults.md` and the proposal (the "not in the draft" refusal into the core) go to 4P's notes (core,
  next; `unapply/template.rs`, `library/landing.rs`, `draft/model.rs`).
- 4L r1: reviewer PASS; inspector 4 blocking (3 in the `--yes` boundary), 8 nits. Rulings for fix r1 (first merge
  main, which now holds 4J: expect the small conflict in `commands/named.rs`):
  - Finding 1: the draft apply's refusal echoes the identifier through the same `escaped_cut`; a test.
  - Finding 2: `ctxm config library` replaces only the value and keeps the comment above `library` (an entry API
    that sets the value in place, within the indexing lint); a test with a comment above the key, against the file's
    bytes.
  - Finding 3: the `--yes` abuse tests snapshot the library too (`expected_runs::snapshots`), for release above all.
  - Finding 4: abuse inputs with ESC, a newline and U+202E inside the first 64 characters; the echo is escaped.
  - Nits 6-12 fixed as written; nit 9: `Confirmation`, `Identified`, `asked` and `say_aborted` move into a shared
    `commands/confirmation.rs` (4L is the cli tidy item; not left to 4Q); nit 10: `Output::note`'s doc says it writes
    one stderr line as given. Nit 5 and the first proposal (core's `escaped_cut` public, the CLI copy gone) go to 4N
    (core). The inspector's two `Docs:` lines (`escaping.md` names the cut; `output-and-exit-codes/README.md` wrap and
    `status`'s exit 1) are fixed in this round.
- 18:00: the Opus rule ended; inspector and foundation-worker are dispatched on their files' models from now. Owner told.
- 4P submitted (44b71bfe). The `LayerKey` re-export was optional ("may"); not needed. Inspector (file's model) ∥ reviewer r1.
- 4L r2: inspector 0 blocking, 6 nits. Merged (dc5a79f8, 2 rounds, check and audit 0). The nits and the two
  proposals go to 4Q's notes. Two are pre-existing defects at a boundary, so 4Q treats them as required with abuse
  tests: clap's own error printed raw (`main.rs:66-67`: an unexpected argument or bad value echoed whole and
  unescaped; cli rule 5, network-security 3), and `ctxm config library` dropping a comment after the value on the
  `library` line (the doc promises every comment kept). T-4 probes clap's echo too.
- 4P r1: reviewer PASS; inspector 1 blocking (the two-versions extension note and `clash.md` still send plans to
  `listed_at` + `line_at_commit`), 12 nits. Rulings for fix r1:
  - Finding 1: the extension note, `clash.md:10` and `line_at_commit`'s doc name `clashes_of_plan` as the way a plan
    finds its clashes.
  - Nit 5: `PlanClashes::groups()` goes; callers match the enum, so a caller cannot show "no clash" for "not read".
  - Nits 2-4, 6-13 fixed as written (2: a test of `UpdateTo::Commit`; 3: the `catches:` line names what it catches; 4:
    the unread test compares the plan with the same plan on a healthy store; 6: the plan functions back to 20 lines
    or a reason line, docs naming the clashes; 8: the grouping test moves to `library`, one public path; 9: `expect`
    for the invariant; 11: the support moves under `update/tests` or `history/tests`; 12: the rule sources name main
    on the owner's delegation and `ctxm/plans/v0.8.md`, "Main's answers (2026-11-28)").
  - The inspector's `Docs:` lines in scope are fixed (`draft.md` `NotListed`, `plans/apply/` and
    `unapply-plan/several.md` name the clashes). The wiki line-length rule is the librarian's (W3).
  - Proposals: removing `line_at_commit`/`ClashLine` goes to 4N; T-4's known-limit line corrected by main now (no clash
    in the plan and none in status).
- 4P r2: inspector 0 blocking, 2 nits. Merged (37c4a2b5, 2 rounds, check and audit 0). Nit 1 (the two-versions
  README line 28 says the CLI and API "do not yet show" the warning): 4Q's wiki scope gains that page and rewrites the
  line to say where the CLI and API show it (4R's names the API side in its own pages). Nit 2 joins 4N's
  `line_at_commit` removal.
- 4Q and 4R start (both after 4P; no shared area). 4R is a foundation item, now on its file's model.
- 4Q submitted (451bf126). Main accepts the files outside the scope line (the 4L notes name them; the boundary fixes
  need `main.rs`, `config.rs`, `error.rs`). `NO_COLOR` and a closed pipe are not saved tests (status has none; the
  warning is plain text, and a test asserts no ESC): T-4 checks both through the binary. `config library`'s byte tests
  stand for its abuse case; T-4 adds a binary run with a snapshot. Proposals kept: `diff-incoming-help-no-warning`,
  `shared-left-out-note`.
- 4Q r1: reviewer PASS (1 nit); inspector 2 blocking, 13 nits. Rulings for fix r1:
  - Finding 1: a clap refusal keeps clap's whole error statement (its lines up to the usage or tip block, joined with
    "; "), escaped and cut at 300, so a missing argument is named; the hint names the command's own help (`ctxm
    <command> --help`). A missing subcommand prints the command's help on stderr with exit 1, as before 4Q (ctxm's own
    text). Tests: each missing-argument command names its argument; bare `ctxm`, `ctxm draft` print help, exit 1.
  - Finding 2: records keep the order 0.7 documented; the `clash` records go after them: after the downgrade `mark`
    records of an update plan, after the `conflict` records of `up-to-date`, after every `draft-*` record of `draft
    show` and the draft apply, before `change`/`conflict` of a plan. `docs/cli.md`'s rows say so; tests pin each.
    The human order stays (the warning before the files).
  - Nit 3: `draft show --out` gives the warning with its summary (and the records in porcelain); `draft show <file>`
    stays without (its stdout is the file); the docs qualify both.
  - Nit 6: line ends are restored to CRLF only when every line end of the file is CRLF; a file with mixed ends keeps
    toml_edit's; a `library` key that is a table is refused, one line, nothing written. Tests.
  - The two proposals are taken here (4Q touches both and is `boundary: yes`): `config library` writes through a
    temporary file and a rename (cli rule 10), and the reason of the `left out` notes is cut as refusals are.
  - Nits 4, 5, 7-14 fixed as written (5: the note names the project in `update --all`; 13: `update --all` porcelain,
    the unread note in update, `draft show` and `unapply --template`, and the `damage_manifest` doc). Nit 15: the
    two-versions README line names the CLI reviews only; 4R adds the API replies to it (4R's scope gains the page).
  - The inspector's `Docs:` lines in 4Q's scope are fixed.
- 4R submitted (c81926d6). Main rules its four points: (1) `clashes` as a state union (`read` with groups, `unread`
  alone) rather than a boolean beside a list: accepted, it carries the 4P r1 ruling across the boundary; (2) the new
  `wiki/pages/server/plan-warnings/` folder and its `server/README.md` row: accepted (the scoped pages were full);
  (3) `getIncoming` names no remedy (an update moves every listed template to its latest release, so none is newer):
  accepted, 5V and T-4 expect the remedy on the draft screen only; (4) `PinKind` lists `now` though no plan sends it:
  accepted, a total mapping of the core's words (rule 9). The two-versions README line 28 is written whole by 4Q's
  fix round (CLI reviews and the two replies), not by 4R. Proposals: the unopenable-release fixture and the shared
  two-versions fixture for the server tests go to 4K; core `pin_words()` and a core word for the clash state go to 4K
  (rule 9: the state word is today the server's serde tag); 4N keeps `unread()` removable; "why clashes were not
  read" on the web is an RC feel item.
- 4R added the API paragraph under the two-versions README line 28 itself (0770d9c1, its earlier queued note); main's line about 4Q writing it whole is withdrawn: 4Q's line 28 names the CLI reviews only, as first ruled. Inspector and reviewer told to judge at 0770d9c1.
- 4R review r1: PASS. Its observation: an undeclared query field (`&evil=1`) is ignored with 200 on every operation.
  Network-security rule 1 says reject undeclared properties, so this is a defect from before 4R, not a choice. Main
  places it as a small fix item `v0.8-query-fields-refused` (problem-solver, `crates/server`, boundary yes): every
  operation refuses a query field the contract does not declare with 400 `bad-request`, nothing written, a test per
  operation group; runs after 4R merges (same crate), before T-4.
- 4R r1: reviewer PASS; inspector 1 blocking (the two-versions README contradicts itself: line 28 says the API does
  not yet show the warning beside 4R's new paragraph saying it does), 8 nits. Main had first ruled the line 4Q's, then
  4R's paragraph landed; the merge is held until it is fixed (an inspector's blocking finding is not overruled).
  Rulings for 4R fix r1: line 28 loses "and the API" (it says only the CLI does not yet show it); 4Q leaves line 28
  alone and rewrites it after 4R merges, merging main first. Nits 2 (`types.ts` re-exports `clash-types.ts`) and 3
  (the stub's hostile group: two version pins, in the draft reply only) are fixed here, since 5V builds on them.
  Nits 4-9 and the proposals go to 4K's notes (the shared module out of `incoming/`, a forced `pin_words()`, the
  4 KB test's sizes, `ClashPin` as a `oneOf` over `kind` inside the unreleased 0.7.0, the test support, the stale
  headers, the `Docs:` lines).
- 4R r2: inspector 0 blocking, 2 nits. Merged (33844cb4, 2 rounds, check and audit 0). Both nits go to 5V (web, next
  in `web/`): `types.ts` back to 200 lines or its reason line, with a true header; a hostile clash group without a
  remedy in the stub's `getIncoming` if the update screen draws groups itself, and a test of the hostile `links`.
- 5V starts (web, after 4R); `v0.8-query-fields-refused` starts (server, after 4R). 4Q is told to merge main and
  rewrite the two-versions README line 28.
- 4Q fix r1 (fc97780d, main with 4R merged). Main accepts the joining choice (a clap line ending in `:` is followed by
  a space, not "; ") and `ctxm -C x` as a one-line refusal naming the subcommands. The changed order assertion in
  `draft_show_warns_before_the_files_it_would_write` is the ruled order, not a weakening. The binary test of
  `update --all`'s project-named unread note goes to 4K (it owns `tests/e2e/src` next and can build the fixture).
- 5V submitted (085d91bf); inspector ∥ reviewer r1. The wording ("warning: clash", "clashes not read … This does not mean nothing clashes.", "the library as opened" for `now`) is a feel item for RC.
- 4Q r2: inspector 0 blocking, 9 nits. Merged (0f2a6bde, 2 rounds, check and audit 0). Two nits change what a user
  meets, so main makes them required in a small follow-up `v0.8-cli-followups` (problem-solver, `crates/cli`, boundary
  yes), started now as no other item holds the cli crate:
  - finding 2: `config library` refuses a read-only config (as 0.7's `fs::write` did) and writes through a dangling
    symbolic link to its target, or refuses it, never replacing the link by a file; `docs/cli.md` says what happens to
    a link and a hard link; tests;
  - finding 5: the cut counts the printed (escaped) text, so the line is bounded at 300 as the docs say; a test of 300
    bidi marks;
  - and the rest as written: finding 1 (the hint stops at the first word clap refused), 3 and 4 (the docs' lead
    sentences), 6-9 (a `catches:` line, `in_form_of`, `release_manifest`'s parameters, the leftovers, the
    `clash-warning.md` lines).
- 5V r1: reviewer PASS; inspector 1 blocking (`types.ts` still 201 lines, though the report said 200), 7 nits.
  Rulings for fix r1:
  - Finding 1: `types.ts` at 200 lines, checked with `wc -l` in the report.
  - Nit 2 and its proposal, taken here: one shared warning note (a component in `web/src/lib/ui/` or one class)
    replaces the copies in `DraftSetup.svelte`, `DraftFile.svelte` and `ClashWarning.svelte`; its bar against the
    note's own background reaches 3:1 in both themes (web-ui rule 10: the inspector's arithmetic gives 2.9:1 in the
    light theme), and the pair joins `ui-contrast.test.ts`.
  - Nit 5: the stub sends only names the server can send (markup, quotes, U+00A0); the control and invisible
    characters leave the clash group. Tests that pinned them follow the stub (not a weakening: the server refuses
    those characters before any plan, 4R's case 17); the escaping of such characters stays tested where `Shown` and
    the labels are tested.
  - Nits 3, 4, 6, 7, 8 as written (3: a unit test of `pinWords` including `now`; the `?.` stays until 4K's `oneOf`;
    8: `pinWords` joins `draft/words.ts`). The inspector's `Docs:` lines on the web-ui pages are fixed.
- v0.8-query-fields-refused submitted (b9548622): 14 of 20 operations had accepted an undeclared field, four of them
  writes. Main accepts the one mechanism (`Params<T>` with a closed `T`, `NoParameters` as one extractor argument on
  the nine operations without parameters). Main takes the wording proposal into the item before review: the server's
  refusal says the stub's words ("unknown query parameter `x`", and its duplicate form), one line, not axum's
  "Failed to deserialize query string: …", which reads as an internal error; the contract example and the test follow.
  The `Docs:` lines on the server pages are fixed in the same step.
- 5V fix r1 (edccb16d): `types.ts` 200 (main checked with wc -l). The light `--color-warning-border` moves from #bf8700 to #9a6700 for 3:1; it also darkens the withheld and fragment-screen bars (a feel item for RC). Proposal `warning-bar-one-style` kept for the next web item.
- 5V r2: inspector 0 blocking, 4 nits. Merged (a7c95d3c, 2 rounds, check and audit 0). The nits (a header sentence,
  two long lines, one note-finding helper in `web/tests/helpers.ts`, a bullet's wording) join proposal
  `warning-bar-one-style` for the next web item.
- v0.8-cli-followups report 1 (8d72d71f). Main rules its proposal: the `--yes` echo also bounds the printed text
  (64 printed characters, an escape counting as what it prints), so every refusal that shows outside text is bounded
  as its docs say; `docs/cli.md` 77 and 339 and the expected echo in `cli_yes_identifier_refusals.rs` follow (a stricter
  bound, not a weakening). Done in this item before review. The core's `Names::cut` goes to 4N.
- v0.8-query-fields-refused: reviewer PASS, inspector 0 blocking, 10 nits. Merged (a6096226, 1 round, check and audit
  0). The nits and proposals go to 4K's notes (server, next): tags covering every operation, the stub's 415 order and
  `guard.md`, the echoed name cut and its backtick quoting, the words compared with the contract example, the web
  test tied to the contract, failure texts naming the call, the docs' two sentences, the stub's dead hand lists, and
  the bad-value echo.
- v0.8-cli-followups report 2 (13d1b39d): the `--yes` echo bounded at 64 printed characters; `escaped_cut` removed
  from the cli crate. Inspector ∥ reviewer r1 on 8d72d71f + 13d1b39d.
- 4K stopped before any change (too large: four crates, the contract and the stub, about 25 asks; and the shared
  contract cases need a pattern none exists for). Main splits it as proposed, keeping the crate rule:
  - `REQ-010-4Ka-release-store-core` (foundation-worker; core + library-git, boundary yes): the original 4K parts,
    `one-commit-id-check`, core `pin_words()` and the clash-state words, `flatten_at` returning its release (a return
    type that derefs to `Flattened`, so the CLI compiles untouched), the abuse cases through the binary in
    `tests/e2e/src/lock_pins.rs`.
  - `REQ-010-4Kb-server-followups` (standard-worker; server, contract, stub, web tests, boundary yes; after 4Ka):
    every server, contract and stub note given to 4K.
  - `REQ-010-4Kc-e2e-fixtures` (standard-worker; `tests/e2e/src` and the server tests' fixtures; after 4Ka and
    `v0.8-cli-followups`): the fixture notes.
  - The shared contract cases: one generic case file over the `ReleaseStore` port, included with `#[path]` by the
    core's tests (on the double) and by `library-git`'s tests (on the adapter). No new crate and no new dependency
    edge; the double stays under `cfg(test)`. The adapter builds its shared-prefix case its own way. Main's decision
    on the owner's delegation; it sets the pattern for future ports and is recorded for the RC report as a proposed
    ADR-023.
- 22:40 v0.8-cli-followups merged (5e580fe0) after reviewer PASS and inspection r1 with no blocking finding. Main's ruling: the nine nits are not a fix round; they wait as proposal `cli-followups-r1-nits` and are sorted with the group's proposals (finding 1, the 40-link bound, and finding 4, the non-UTF-8 option hint, are candidates for a fix item in v0.8-docs-files-followups). Cases 45-63 join the T-4 caselist.
- 23:11 4Ka submitted (5a7d4c4a, 72f4eac7 on fa546702). Main's rulings on its two unforeseen cases:
  1. "Refused with the template named" is not met: the commit-pin refusals name the id only, with 4A's words. The point stays in REQ-010's acceptance and is not dropped. Naming the template changes refusal words in core, server and cli, so it is a new plan item, `REQ-010-4Kd-pin-refusals-name-template` (standard-worker; core `ApplyError`/`UpdateError::UnknownCommit` and the ambiguous refusal carry the template, server `api/refusal.rs`, cli `unapply/taking_out.rs`; the 4Ka e2e tests then assert the template too). It runs after 4Kb (server) and before T-4. 4Ka is reviewed without it. Its proposal (line 157) is placed there.
  2. A lock pin that is a tag object's id: `unapply --template` now refuses; `update` moves off it and `status` notes it, as for any commit the library cannot open. Main keeps that for 0.8 (no behaviour change outside the item's scope); proposal `lock-pin-not-a-commit-update-status` goes to the owner at the RC with the RC report.
  - The other proposals: `ListedOnce` in the project status and `update --all` goes to 4N (as `open-each-release-once`); `release-writing-tests-into-contract` and `e2e-shared-abbreviation-hashing` saved (the latter for 4Kc).
- 23:40 4Ka merged (e5046bb3, 1 round): reviewer PASS, inspector 0 blocking + 13 nits → proposal `4ka-r1-nits`; proposals `flattened-at-no-deref`, `contract-cases-rule-line` (a template-managed rule: owner at RC, with ADR-023), `release-leftover-objects-kept` (owner at RC, with T-3 observation 3), `listed-once-error-test` (to 4N); the inspector's `open-error-unreadable-pin` addition joins that proposal. Cases 1-29 in `ctxm/tmp/v0.8-T-4/caselist-4Ka.md`. Order now: 4Kb (server) ∥ 4N (core); 4Kc after 4Kb (both touch the server tests' fixtures); 4Kd after 4Kb and 4N.
- 2026-11-29 09:2x 4Kb submitted (c67be1ce on e5046bb3). Main's rulings:
  - `ClashPin` as a `oneOf` with a discriminator and each variant's `kind` a `const` of its one word, `PinKind` removed: accepted. The fixed words are still listed in the contract, one per variant, and the words test compares them with the core's `pin_words()`; multi-component rule 9's "as enums" is met by the closed set of consts in the mapping. Recorded for the RC report with the worker's proposal (the alternative, `allOf` over a kept `PinKind`, needs checker support).
  - "Not done as asked", first point: comparing the `undeclaredParameter` reply with the contract's example covers the message only, not the code field. The ask is the whole example; it is part of the item and goes into round 1's fix with any findings. Second point (an undeclared parameter with a non-JSON body to the real server): the ask named the stub's order; the server's guard order is covered elsewhere; accepted.
  - Proposals: `one-escaped-cut-core` saved (fits 4N's `Names::cut`; sorted at group end); `line-endings-test-template-lint` saved. The Docs line on the core's `PinKind` comments goes to 4N (core in flight) if it is still open, else W3.
- 2026-11-29 09:14 4Kb round 1: reviewer PASS; inspector 3 blocking (1 bad-value refusal reachable via checkTemplate's save and untested for words, stub words differ; 2 the words test compares the web PinKind nothing uses; 3 the undeclaredParameter example compared by message only) + 12 nits. Merge held; fix round 1 to problem-solver with all 15 findings: the three blocking must be fixed; nits inside the item's scope fixed where they change no behaviour beyond the item (main's ruling: 5 with the inspector's first proposal, a server test of the lost-commit refusal; 8, 9, 12-15 and the five Docs lines are in scope; 4, 6, 7, 10, 11 at the solver's judgement, else proposals). Proposals `stub-escaper-shared-vector`, `stub-content-type-essence` saved. Cases 1-31 in `ctxm/tmp/v0.8-T-4/caselist-4Kb.md`.
- 2026-11-29 09:15 4N submitted (a97886cf, 5124f477 on e5046bb3). Main's rulings on what it left undone:
  - Retiring `Releases::read` needs the server (`versions.rs`, in 4Kb's fix round now) and the e2e tests; it moves to 4Kd, which already spans core, server, cli and e2e tests and runs after 4Kb and 4N. 4Kd also has the server use the core's `escaped_within` (proposal `one-escaped-cut-core`, placed) and fixes the core comments naming `PinKind` (4Kb's Docs line).
  - "The history built in two places in `update/whole.rs`": left as is; the inspector judges whether the note's second place exists.
  - The "0.6 plan and its identifier stay as they were" claim: unchanged code; the reviewer checks the hashed inputs if a probe can, otherwise it becomes a T-4 case.
  - Proposal `cli-status-unreadable-line-docs` saved; the changed human `unreadable` line (template named once, quotes escaped) is recorded as an RC feel item.
- 2026-11-29 09:23 4N round 1: reviewer PASS; inspector 2 blocking (1 N1 still `Edited` when every versionless link was left versionless; 2 the N2 invalid-latest-release test never reads the release's file) + 9 nits. Merge held; fix round 1 to problem-solver: both blocking fixed; nits 3, 4, 5, 6, 7, 10, 11 and the five Docs lines in scope, plus the reviewer's Docs lines (own-layer-defaults.md:33; the 0.6 identifier wording in own-layer-unapply.md:21, unapply/own.rs:74, unapply/identity.rs:57 corrected to what is true, the hash cause left to proposal `unapply-identifier-0-6-claim`); nit 8 at the solver's judgement (a name saying "any commit opens"); nit 9 accepted as kept. On nit 3, main rules `ReleasePlanRefused` keeps `Store`'s HTTP answer (500 `library-unreadable`) unless the solver shows a reason; the server arm is 4Kd's if it needs a change. Proposals `listed-once-more-callers`, `apply-at-commit-helper-guard` saved. Cases 1-28 in `ctxm/tmp/v0.8-final/caselist-4N.md`.
- 2026-11-29 09:31 4Kb fix r1 done (b5a78742, a97efeac): the three blocking fixed; the contract gains a `BadRequest` example `unreadableValue` (inside unreleased 0.7.0; main accepts it as the one set of words). Findings 4, 6, 11 and the rest of 10 left as proposals (`query-missing-field-structural`, `server-requested-checked-name`, the two stub proposals extended); `lost-commit-arm-core-test` saved. Inspector r2 on the fix.
- 2026-11-29 09:39 4Kb merged (677ef808, 2 rounds) after reviewer PASS and inspection r2 with no blocking finding. r2's 3 nits → proposal `4kb-r2-nits`; proposal `lost-release-commit-fails-template` (one lost release commit makes every read of that template a 500) goes to the owner at the RC; cases 32-40 added to the 4Kb caselist (32 replaces 26). 4Kc starts (`tests/e2e/src` and the server tests' fixtures are free).
- 2026-11-29 09:43 4N fix r1 done (7ffc68cf, 21369578, 2462791e): both blocking fixed; `ReleasePlanRefused` removed for a narrow `LinksRefused` (no HTTP answer changes, 4Kd needs no server change for it); nit 11 cuts the raw form where the escaped one is cut (no caller prints it today). Inspector r2 on the fix. Proposal `core-comment-rewrap` saved.
- 2026-11-29 09:51 4N merged (24b50e74, 2 rounds) after reviewer PASS and inspection r2 with no blocking finding. r2's 4 nits → proposal `4n-r2-nits`; proposals `unreadable-names-released-file` and `status-unwritable-links-word` (both change what status says: owner at the RC); the inspector's trace proposal joins `unapply-identifier-0-6-claim`. Final-test cases 29-33 added. 4Kd waits for 4Kc: both touch `tests/e2e` (`cli_pin_object_ids.rs`, `released_templates.rs`), so main does not start it beside 4Kc; v0.8-docs-files-followups waits for 4Kd (both touch docs and the cli).
- 2026-11-29 09:52 T-5 starts now on c7b68b6a, beside 4Kc: milestone 5's items (5A, 5B, 5T, 5V) and their web dependents (4R, 4Kb) are all merged, and the release-tester writes nothing in product code, so waiting for 4Kd gains nothing for T-5. Its inputs: REQ-010's requirements and acceptance, milestone 5's test line, the six T-5 caselists, the commit.
- 2026-11-29 09:54 4Kc submitted (fbaf76d8 on 677ef808). Main's rulings: the unread-clashes fixture is a lost release tree of a template the project does not use, not "a damaged release newer than any a project moves to"; the plan's wording cannot be built (a damaged latest is a hard move error; a broken manifest fails `list_templates`) and the fixture meets the note's purpose (clashes unread after every move, the run goes on), so it is accepted. The changed fixture values (fragment text, `CONTENT_MARK`, python's release times) are for the inspector to judge against "a fixture move must not change what a test checks". Proposal `update-all-unreadable-template-stops-run` goes to the owner at the RC (behaviour of `update --all`).
- 2026-11-29 10:02 4Kc round 1: reviewer PASS; inspector 1 blocking (the saved `object_ids_distinct` test hashes 16^n candidates for a clock-chosen prefix, and in rare runs overruns or panics, far more often than the flake it guards) + 9 nits. Merge held; fix round 1 to problem-solver: the blocking finding fixed (a test of the rule that is fast and deterministic on every run, or none if the rule is shown another way); nits 2-10 in scope (6 with the inspector's second proposal: one shared "python released, tools linking python@1.0" fixture), plus the three Docs lines. Proposal `library-git-objects-prefix-rule` saved (library-git tests, outside 4Kc). Cases in `ctxm/tmp/v0.8-T-4/caselist-4Kc.md`.
- 2026-11-29 10:03 T-5 FAILED on c7b68b6a with 3 defects (report `ctxm/tmp/v0.8-T-5/report-T5.md`): D1 `scripts/browser-check.sh` fails 5 of 5 drivers (fixtures apply never-released templates, refused since the 4-series); D2 after "Stay" the selector shows a version the page does not; D3 focus lost after a version change. §2.7, A1.2, amendment 1's web warning and 5A's abuse cases passed. Main: one fix item `v0.8-T5-defects` (problem-solver; `scripts/browser/**`, `web/src/**`, their tests and pages), retested at the final test. It also takes the tester's first proposal, a driver or tour entry for a version's address and for IncomingScreen and DraftScreen on a real clash, because milestone 5's test line asks the browser check for a version's address after reload and back (5T's done-when); and the second proposal if 4Kc's lost-release-tree fixture shape gives the unread state on the real server without a test hook, else it stays a proposal. The tester's denied fixture edit was right to stop at; nothing to retry.
- 2026-11-29 10:20 4Kc fix r1 done (3cdf29ba): blocking fixed (fixed-second head, bounded searches, five-digit cap with a named refusal); nits 2-10 done. Inspector r2 on the fix. Proposal `e2e-fixed-signing-second` saved.
- 2026-11-29 10:27 4Kc round 2: inspector 1 blocking (the five-digit refusal fails a check for the clock's choice of id about one run in 11,000, more often than the flake the item was to make impossible; it came from main's bound) + 5 nits. Main does not overrule it: fix round 2. Main's ruling on the fix: take proposal `e2e-fixed-signing-second` for every fixture whose head a helper pins (`coding_released`, `unapplied`, `locked_by_0_7` and any other caller of a head helper), signing at fixed seconds that keep the commits' order and spacing, so their ids are the same on every run and the refusal can only fire on every run or never; then "no test fails for the clock's choice" is true. Nits 2-6 and the two Docs lines in scope. Placed: the proposal is deleted once merged.
- 2026-11-29 10:28 v0.8-T5-defects submitted (a1fcb1cc..9edec051 on fbc1b03a). Main's rulings: "Show the latest" dropping focus to the page is the same web-ui rule 11 gap as D3, inside this item's defect class; it is in scope and goes into the fix round with any findings (known to the inspector and reviewer). The `docs/scripts.md` driver table goes to v0.8-docs-files-followups (proposal `scripts-md-driver-table`). The fixture's deletion of one git object inside its throwaway root is accepted as within 5T's boundary (no new port, process or outside write).
- 2026-11-29 10:35 v0.8-T5-defects round 1: reviewer PASS; inspector 1 blocking (the known "Show the latest" focus drop) + 10 nits. Fix round 1 to the same problem-solver: the blocking finding with a test that presses the button; nits 2-11 in scope (5 with a containment check that the deleted path is under the root's library, failing closed); the five Docs lines. Proposals `browser-root-git-ceiling` (changes every driver's environment) and `app-wide-focus-after-screen-change` (one focus rule for Back, Forward and links on every screen: a web-ui rule 11 decision for the RC, the owner's to see) saved. Final-test cases in `ctxm/tmp/v0.8-final/caselist-T5-defects.md`.
- 2026-11-29 10:45 4Kc merged (8f975119, 3 rounds) after reviewer PASS and inspection r3 with no blocking finding. Main's ruling on r3 nit 2: one fixed second for all of a fixture's commits is accepted against the "order and spacing" wording; the ties match what the clock gave (one second), and no test reads such a time; recorded with the nits in `4kc-r3-nits`. 4Kd starts (tests/e2e, core, server and cli free; v0.8-T5-defects is in scripts/browser and web only).
- 2026-11-29 10:54 v0.8-T5-defects round 2: inspector 1 blocking (the fixture's containment guard has no saved abuse case; `boundary.md:44` and network-security rule 13 require one) + 6 nits. Main's ruling: rule 13 applies to a fixture guard too; no exemption. Fix round 2: the guard becomes testable (exported from a module of its own) with a saved abuse case (a path outside, `..`, absolute, a symlink out, a missing file: refused, nothing deleted), its file named in `scripts/lib/script-tests.sh`. Nit 3 is taken into this item, not left a proposal, because this item made it one list entry away: every fixture's git run first checks that the root's `lib/.git` exists and refuses otherwise (fail closed, saved abuse case), and `Root.environment()` sets `GIT_CEILING_DIRECTORIES` at the root (proposal `browser-root-git-ceiling` placed here). Nits 2, 4-7 and the Docs lines (the dangling proposal pointer replaced by the rule's words) in scope; `docs/scripts.md` stays with the docs follow-up; proposal `hidden-characters-nbsp` saved.
- 2026-11-29 11:01 4Kd round 1: reviewer PASS; inspector 1 blocking (a lock pin of 4K's abuse cases on a template other than the one the library is opened at is still refused without the template, `releases/listing.rs:107-132`) + 10 nits. Fix round 1 to problem-solver: finding 1 with e2e cases 1-4 of the inspector's list saved; nits 2-11 and the five Docs lines; the inspector's first three proposals are taken in (they hold the same acceptance: the 4A-era e2e files assert the template; a server contract test that an update preview to an unknown or ambiguous commit answers `plan-refused` naming the template; one core type or helper for "a refusal of a template's commit pin" used by every place, which settles nit 4). The fourth (bound the echoed `--commit` text by `escaped_within`) is taken in too: these are the item's refusals, network-security rule 3 asks for it, and the item already changes their words; the bound is 64 printed characters, as `--yes`'s echo. Cases in `ctxm/tmp/v0.8-T-4/caselist-4Kd.md`.
- 2026-11-29 11:10 v0.8-T5-defects merged (597f749d, 3 rounds) after reviewer PASS (r1) and inspection r3 with no blocking finding. r3's 8 nits and 3 proposals → proposal `t5-defects-r3-nits` (the ceiling at the root's parent with a `:` refusal is the first to sort at group end). Final-test cases added. D1-D3 are retested at the final test, per the plan.
- 2026-11-29 11:27 4Kd fix r1 done (8aa1426f): finding 1 fixed through one core type `CommitPin`; all four proposals taken in. Main accepts the deviation on (b): no API operation takes a commit to move to, so the recorded-pin refusal is tested on the draft preview, the one API plan that opens a recorded commit pin. The recorded-pin words changed (template first, why it is named, what to do) and the `open_at` path no longer prints the library path: accepted as the item's change. Proposals `template-name-of-reference-older-links`, `library-commit-pin-http-status` and `incoming-checks-replaced-commit-pins` (the last two change behaviour or the contract: owner at the RC) saved. Inspector r2 on the fix.
- 2026-11-29 11:37 4Kd merged (62d3ccfa, 2 rounds) after reviewer PASS and inspection r2 with no blocking finding; r2's 8 nits and 4 proposals → `4kd-r2-nits` (the `unapply --template` version-pin order question goes to the owner at the RC). All REQ-010 milestone-4 items are merged: T-4 starts on 62d3ccfa (release-tester; requirements, acceptance, caselists, commit). `v0.8-docs-files-followups` starts beside it (problem-solver, `docs/**` and the small CLI nits ruled for it): it writes only `docs/` and, for the two CLI nits, `crates/cli`; T-4 tests the fixed commit, so the two do not meet.
- 2026-11-29 11:46 T-4 PASSED on 62d3ccfa: every requirement and acceptance scenario of milestone 4, every plan path of "two versions write one entry", the 0.7 project, REQ-011 unapply on version pins, T-3 observation 5 (resolved), the abuse cases sampled (about 190, none failed), `library status` 0.12 s at 3000 loose tags, audit clean. Coverage of the 19 caselists is partial by the tester's own count; the cases not run (permission, damaged-library, pty, withholding, draft-pin) are carried to the final test (`ctxm/tmp/v0.8-final/carried-from-T-4.md`). The known limit observed: silent in plan and status, as main's answer 4; it goes to the RC report. Observations 1 (`update --all <t>` heading names every template), 2 (the hint past an unknown option, cli-followups nit 3) and 6 (no newer-version fact for a commit pin) go to the RC report as feel items.
- AD-C6, AD-T-C and AD-E: AD-C6 is this project's first collection through `scripts/metrics.sh`, which runs the collector's code-running files; by the AD-B5 ruling those wait for the owner's review at the RC. So AD-C6 does not run before the RC, AD-T-C cannot, and by Q-M6 the RC record says metrics start after 0.8. AD-E goes to the first librarian batch after AD-T-C.
- Order now: the docs follow-up (running) → W3 (librarian maintenance for milestones 4 and 5, nothing in flight) → 6A → the final test (with the carried cases and the T-5 retest) → the RC.
- 2026-11-29 11:51 docs-files-followups submitted (c2b2cd2c on 62d3ccfa): every `docs/` line still holding fixed; cli-followups findings 1 and 4 fixed with tests. Main's ruling on nit 3 (the hint walks past an unknown option): docs and the earlier ruling promise the word refused; it is a small cli fix with a test and joins this item's fix round if the inspector or reviewer finds anything; otherwise it is sorted with the proposals at the group's end. Proposals `scripts-5u-nits`, `web-ui-docs-selector-clash-card` saved. Inspector ∥ reviewer r1.
- 2026-11-29 13:50 docs-files-followups round 1: reviewer PASS; inspector 0 blocking, 9 nits, 6 Docs lines on `docs/`. Main's ruling: nothing blocks the merge, but `docs/` lines have no other home (the librarian writes only `wiki/`), and nits 3, 6 and 7 are wrong sentences this item wrote; so one fix round on the same branch before the merge rather than a second item: the six `docs/` lines and nits 3-9; nit 5 / cli-followups nit 3 (the hint walks past an unknown option) is fixed in `command_path.rs` with a test, as the docs and the earlier ruling promise; nits 1 and 2: keep `content_path`'s bound and say in `docs/cli.md` that the kernel's own count of every link on the path may refuse first, and drop the 41-link test's claim to catch the bound (say what it does catch). Only the inspector looks again.
- 2026-11-29 14:11 docs-files-followups merged (7be6ae7b, 2 rounds) after reviewer PASS and inspection r2 with no blocking finding; r2's 4 nits and 2 Docs lines → `docs-followups-r2-nits` (the `docs/cli.md:549-552` hint sentence for a word after `-C` and a bare `-` sorts with them). Nothing is in flight: W3 starts (librarian maintenance for milestones 4 and 5, plus `wiki-recheck-stale-pages-a` and the wiki line-length rule), with the commits since W2 (`ctxm/tmp/v0.8-W3/commits.txt`), the task names and every `Docs:` line in their folders. The group's task folders are deleted only after W3.
- 2026-11-29 14:36 W3 done on main (f28d1f77..f69bceac): every `Docs:` line checked against the code, stale names fixed, eight pages added, the wiki wrapped at 120 characters (a form note in `development/wiki-pages.md`, not a Rule line; a check for it is a proposal). Main's answers to its gaps: (1) no pointer from `api-contract.md` needed, `server/template-versions/` covers the `Version` pattern; (2) the git-ceiling limits (git run in the root folder itself, a path with `:`) are probed at the final test, not written until then; (3) T-2's mode-000 accepted list refused by Nix's line, not the script's, is behaviour: proposal `audit-unreadable-list-words`; (4) and (5) — "linked later" and `use-two-versions` now reaching CLI, API and web — go to the RC report for the owner; (6) the two code comments are already in proposals `unapply-identifier-0-6-claim` and `lost-commit-arm-core-test`. The group's task folders are deleted (their probe scripts kept in `ctxm/tmp/v0.8-final/probes/`); the AD-REQ-009 folders stay until AD-T-C.
- 2026-11-29 14:37 6A starts (standard-worker, from 5d5ae86c). The proposals (196 files) are sorted by a read-only classifier first (`ctxm/tmp/v0.8-proposals-sort/sort.md`); main then places them: class A (no behaviour, inside an approved set) to the planner as cleanup items for after the RC, unless one is a defect that belongs in 0.8; class B into the RC report as questions for the owner; X deleted. "Before the RC, `scripts/update-advisories.sh` runs as its own change (D1)": it rewrites the real `flake.lock`'s advisory inputs, which the owner's standing rule forbids agents to do ("never against the real flake.lock") and a flake input update is the owner's decision (nix rule 3); so it is the owner's step at RC acceptance, and the RC record says the audit ran on the advisory data of 2026-11-26/27.
- 2026-11-29 14:42 Proposals sorted (`ctxm/main/proposals-sort-0.8.md`, kept tracked; 208 rows: A 97, B 77, X 34). Main's placement:
  - X: the 32 files whose every row is X are deleted (done or placed, as recorded); the partly-X files stay with their A or B rows.
  - Into 0.8 now, as one fix item `v0.8-pre-rc-fixes` (problem-solver, boundary yes): `replacement-remove-only-own-staged` (a failed `create_new` deletes a staged path the run did not write, which can be planted: a write outside the plan) and `env-leak-test-diff-path` (the `.env` withholding in `diff.rs` has no abuse-case test, network-security rule 13). Both are defects against the rules, small, and in code 0.8 touched.
  - `rollback-failures-visible` (a failed rollback in a library write is silent): it changes what errors say across several writes and is no regression of 0.8; it goes to the owner at the RC as a known defect with the other B rows.
  - A (97): to the planner after the RC, as cleanup items grouped by area (the sort's seven groups); the library repository's rows as their own plan. They change no behaviour, so the RC does not wait for them.
  - B (77): into the RC report as the owner's questions, with the sort's one-line question each; those already ruled "owner at the RC" are among them.
- 2026-11-29 14:50 6A merged (32f1dcd5, 1 round, reviewer PASS; release build prints `ctxm 0.8.0`; the owner's installed ctxm is untouched).
- 2026-11-29 14:54 v0.8-pre-rc-fixes submitted (d349e14b, 432b893d): the staged write removes only what it created, a planted file, link or folder is refused and kept (new refusal words: names the staged path, what to do); the `getLocalDiff` `.env` test now checks the mark nowhere in the reply, with a plain-file control. Inspector ∥ reviewer r1.
- 2026-11-29 14:59 v0.8-pre-rc-fixes round 1: reviewer PASS; inspector 0 blocking, 7 nits. Main's ruling: the refusal's words are new and users see them, and nit 1 can leave a stray ctxm running against a deleted temp home; so one fix round on the same branch before the merge: nits 1-7; the typed result for `replacement::replace` (the inspector's first proposal, settles nit 4: config and registry word their own refusal, with a registry-frame test); the reply-wide mark check for `getIncoming` (third proposal, a test only); the Docs lines on `docs/cli.md` and `config-library.md` (the wiki line is the librarian's normally; this one small line is taken here because no batch runs before the RC, and its `reviewed:` moves). The `transaction.rs` fallback stays a proposal (`transaction-backup-fallback`, outside the item). Only the inspector looks again.
- 2026-11-29 15:16 v0.8-pre-rc-fixes merged (b1df11e9, 2 rounds) after reviewer PASS and inspection r2 with no blocking finding; r2's 6 nits and 4 proposals → `pre-rc-fixes-r2-nits` (the refusal's "Run the command again" where a process id repeats, and the registry line's missing next step, go to the RC report as feel items). The final test starts on b1df11e9.
- 2026-11-29 15:28 Final test PASSED on 990870ee (`ctxm/tmp/v0.8-final/report-final.md`): every requirement of REQ-010 (§1-5, amendment 1, a-l), REQ-011 1-3, REQ-012 1-3 and 1E/1L/1P; T-5's D1-D3 fixed; no new defect. Check 176 s of 300 s; `library status` 0.08 s at the T-3 counts (release build); audit 0 known vulnerabilities, data of 2026-11-26/27, accepted list empty, 4 unsound-class warnings; release binary 9,323,616 bytes. The carried caselists were run only in part (named in the report); what was not run is listed in the RC record as not covered. W4 is not run: the only wiki changes since W3 were made by the two items that changed the code they describe and were inspected with them. Next: tag `v0.8.0-rc.1` and write `ctxm/releases/v0.8.0-rc.1.md`.
- 2026-11-29 15:43 RC record written (`ctxm/releases/v0.8.0-rc.1.md`): drafted from the log and the reports, then its checklist was run as written by a release-tester (`ctxm/tmp/v0.8-rc-checklist-try/`); the 13 corrections it found (helper newlines, step order in checks 4 and 13, the 0.7 binary's path and a library change in check 15, the token address, build first, a git scratch copy for the audit) are in the record. Checks 16-18 were seen only through the browser drivers. Tag `v0.8.0-rc.1` on this commit.
- 2026-11-29 15:54 Owner at RC acceptance (`ctxm/discussions/2026-11-29-rc1-doc-examples.md`): examples with output for the new features. Main: fix item `v0.8-doc-examples` (problem-solver; `docs/cli.md`, a script that captures the examples from the built binary in a sandbox, and a test that compares them), then rc.2. Captured, not hand-written, so they stay true; the comparing test keeps them true on later changes. The RC's other questions stay open.
- 2026-11-29 15:56 Owner: "it's ok if output is a bit made up for readability and point sake". Main relaxed `v0.8-doc-examples`: illustrative output allowed, keeping 0.8.0's real line kinds, labels, marks and refusal words (taken from one sandbox run kept in the workspace); the comparing test is dropped.
- 2026-11-29 16:02 Owner: the RC record is too straining to read (`ctxm/discussions/2026-11-29-rc1-doc-examples.md`). Main: rewrite `ctxm/releases/v0.8.0-rc.1.md` as easy documentation (visual examples, short lists), the readable record is `ctxm/releases/v0.8.0-rc.2.md` (with the doc examples); the long rc.1 record stays as the full detail it links to.
- 2026-11-29 16:04 v0.8-doc-examples submitted (8b4aae04, docs only, +213 lines). Main: its two Docs lines (how a template declares variables; how a link entry is written) are user-doc gaps the owner's request covers; they go into this item's fix round with any findings. Proposal `doc-examples-regenerate` saved for a later release. Inspector ∥ reviewer r1.
- 2026-11-29 16:07 v0.8-doc-examples round 1: reviewer PASS, inspector 0 blocking, 6 nits. Fix round on the same branch (the owner asked for easy reading, and nits 1-2 make examples contradict each other): nits 1-6, the `### ctxm show` section (inspector's proposal), and the two known gaps (declaring variables; writing a link entry).
- 2026-11-29 16:18 v0.8-doc-examples round 2: 0 blocking, 6 nits. Main: a last short fix round (round 3 of 3), since nit 2 lets a reader write a link entry ctxm refuses and the owner asked for documentation that reads easily: nits 1-6 and the `template new`/`template add` example. Then merge.
- 2026-11-29 16:28 v0.8-doc-examples merged (cfff39b0, 3 rounds; reviewer PASS, inspection r3 0 blocking; its 2 nits and the `ctxm serve` sentence → `docs-cli-serve-writes`). The readable record `ctxm/releases/v0.8.0-rc.2.md` is committed; tag `v0.8.0-rc.2`. Product code is unchanged since rc.1's final test (docs only), so no new test run.
- 2026-11-29 16:40 Owner: "Approve, tag v0.8.0" (`ctxm/discussions/2026-11-29-rc1-doc-examples.md`). Main: tag `v0.8.0` on 25dd8653 (= v0.8.0-rc.2), record approved. No user-facing changelog in the repository (none in the root or `docs/`), so none to update. Decide questions 5, 7, 8, 9, 12 and the owner's own steps stay open after 0.8; the 97 class A cleanups go to the planner next.
- 2026-11-29 20:15 (0.8.1, no delegation; within the approved plan) AD-F1 inspection r1 proposal 1: AD-F1 changes code-running files `agents-base` ships (`metrics/program.sh`, `format.jq`). Main: marked so in the progress record and the merge message; the library merge does not publish to the store, and nothing of it reaches a project before the owner's collector review (rule 10).
- 2026-11-29 22:40 (0.8.1; within the approved plan) 7N inspection r1 finding 2: the plan's abuse-case line for 7N says "a link to a file inside the library … refused", but the source nit (`t5-defects-r3-nits` 5) asked only to pin which file is deleted, and refusing it would be a new refusal (not class A, plan "Not class A" on nit 7). Main: the saved case pins today's behaviour (the target is deleted, the link stays, nothing outside touched); the plan's line is corrected to say so; T-2 tests that outcome. A refusal for it would be a request for the owner.
- 2026-11-30 (0.8.1; within the approved plan) 7N fix r1 nit 5: the restored `!isAbsolute(inside)` arm in the shared `isInside` was in main's old fixture predicate and now also reaches `refuseProfileOutsideCache` and `refuseListeningBrowser`. Main: accepted — it can fire only where `relative()` gives an absolute path (another drive), never on the flake's Linux platforms, so nothing refuses differently where the check runs; it tightens, never loosens.
- 2026-11-30 (0.8.1; within the approved plan) 7K rulings asked by the worker. (1) `scripts/probe-0.7-project.sh` builds ctxm 0.7.0 from the local `v0.7.0` tag with `nix build`, as the plan prescribes; on a store without it Nix downloads what that tag's locks pin (seen: 1.1 MiB, and 155 MiB after a garbage collection), named by lock and hash (nix rule 10). Main: this is the plan's route, not a run-time fetch of a new tool (nix rule 9); no new dependency, the same pinned inputs 0.7.0 shipped with. Accepted; the first-run download is told to the owner and goes into the RC record. (2) The fixture's 19-line Rust program under `scripts/probe-0.7-project/` is compiled by no check; accepted for this item, moving it to `tests/e2e/examples/` is proposal `probe-fixture-as-e2e-example`.
- 2026-11-30 (0.8.1; within the approved plan, no contract or behaviour change) 7D came back with three cases. (1) `ChangeKind` has four words (`skip` too) where `ResolutionReview.change` lists three; a resolution never skips. Main: no contract change (that is the owner's); compare as a subset — the words a resolution can produce equal the contract's list, and every contract word is a `ChangeKind` word. (2) `FileState::name()` lives in `crates/core/src/status/mod.rs`, outside 7D's scope line. Main: scope widened to move it into `words.rs` under `fixed_words!` and add its three-sided test (same crate, no behaviour change). (3) `ReviewedChange`'s contract side is written in place on `ReviewedFile.change`/`PreviewedFile.change`, which `Contract::words` cannot read. Main: 7F is merged, so `crates/server/tests/contract/oracle.rs` is free; scope widened to add a reader for an in-place enum and compare all three sides. The other proposals (CodeRisk on the macro, retiring the `*_words()` functions, `///` → `//`) stay proposals.
- 2026-11-30 (0.8.1) AD-T-F: the plan says "a collection on a copy of a collecting project". Main: on the library's synthetic fixtures and a synthetic collecting project only — a copy of a real project carries real transcripts, which no agent runs the collector on (standing rule). Library merges AD-F1..F3 are not published to the store before the owner's review (code-running files).

## 2026-11-30: 7P, the four stale `covers:` entries
- Case: the new stale-`covers:` check (request `w3-proposals`) found four entries that are neither a rewrap nor a git rename. The plan said "anything else stops the item".
- Ruling (within the request set: the request is that a `covers:` path matching no file fails; fixing what it finds is the item's purpose):
  - `worktrees.md`: take `ctxm/tmp/**` out. It is git-ignored, so the check would pass in one checkout and fail in another. The check stays as built (it judges the file system); no design change.
  - `probes/formats/README.md`: `crates/core/src/formats/**` → the folders its sibling pages cover, `crates/core/src/{text,markdown,json,toml,whole_file}/**`, after checking each exists.
  - `archive-drivers/porting.md`: take out `agents/tester/probe-lib.mjs` (deleted in 1D; its successor is already listed).
  - `probing-with-vitest.md`: `web/vitest.config.ts` → `web/vite.config.ts`.
- By the 7P worker, in the item, as its own commit.
