# 2026-11-20: ctxm moves onto its templates; preparing 0.8

## Migration
- Template work for the migration: "let's do all template work for now" (ai-directives REQ-008).
- Draft of ctxm's setup: "Yes, draft it". Switch-over: "Yes, switch over". Old reviewer notes: "yes, delete them,
  then commit, push and switch over". First librarian seed batch: "Yes, seed"; committed on "Yes, commit and push".

## Readiness for the next release
The owner asked: "Is everything ready wit hthe migration to try to do next release in new setup? You can also
propose what else from leftovers here should go into that release".

main's answer (summary): ready except (1) REQ-010 is still in the archive format, (2) 12 open proposals are still in
the archive, (3) the network-security audit rule and the nix time-budget rule are not met; also open: the
`wiki/guidelines.md` update. Proposed 0.8 scope: REQ-010; draft variable values from the CLI and the own-part
default-value fix (0.7's known limit); a dependency audit and a time budget for `check.sh`; Chromium from the flake
for the browser check (main's lean: include); the porcelain-kept-unmanaged correction; wiki housekeeping by the
librarian. Left out: rendering resource limits (before subscriptions), reserved paths (later), TOML spacing ("Later
release", 2026-11-10), test tags and failure history (out of scope for now).

## Decision
The owner: "ok do any prerequisites as you recommend. I want to start a new release in another fresh session to test
new setup."

Taken as the owner's yes to main's recommendations of 2026-11-20:
- 0.8 scope as proposed above, including Chromium from the flake.
- `wiki/guidelines.md` brought to the new setup (`records/` and `agents/` the archive; doc maps instead of the
  finished-task section; front matter and sourced rule lines kept).
- Test tags and failure history out of scope for now (the coding template's no-tagging-command rule applies).
- The folder-README tree stays the wiki's index; full folders are split when a page needs room; archive references
  to old `agents/` scripts stay.
The new request sets REQ-011 and REQ-012 are drafted for the owner's approval in the new session; REQ-010 was
approved on 2026-11-18.

## Starting 0.8 (new session)
- The owner asked: "I thought this release is mainly about versioning. What else is there?" main listed REQ-011,
  REQ-012, the porcelain-kept-unmanaged correction and the wiki housekeeping.
- The owner: "All those approved. Let's begin". REQ-011 and REQ-012 approved; 0.8 scope is REQ-010, REQ-011, REQ-012,
  the correction and the librarian's wiki batches.

## Answers to the doc maps' questions (2026-11-20)
main's numbering (the four questions relayed after the REQ-012 map):
1. `apply --var` on a draft: "saved back into draft" (the value is stored in `draft.toml`).
2. The audit's advisory data: "for now offline".
3. Audit in `check.sh` or review only, and the budget-stop exit code: "No opinion, you decide". main: the audit is its
   own script, run by the reviewer at every review and by the milestone and final tests, not part of `check.sh`
   (rule 12 places it at review; the minimal check stays quick). The exit code for a budget stop is the planner's to
   propose from the scripts' existing codes.
4. The new flake tools: "Why do we need those?"; after main explained: "ok adding those tools to flake sounds good"
   (audit tool with an offline advisory database, and Chromium, approved; the plan names exact tools and pins).
Still open: the REQ-010 map's questions (name syntax with `@`, updating to a named version, one entry or two from two
versions, exit code for an empty release, the lock's two forms).

## Answers to the REQ-010 map's questions (2026-11-20)
1. Names and `@`: "as suggested" (no `@` in a template name; a version is written `<name>@<version>`, nested names
   included).
2. Updating to a named version: "we should eb able to choose specific version".
3. Two versions writing one entry: the owner changed the version form instead: "Let's actually make is so that
   versions are x.y-some-thing with proper sorting in views. We can apply any version to template, but by default we
   apply the highest one, we sort by first version without suffix and then by recently updated, so if we have 2.0,
   2.1-a and 2.1-b where 2.0 was most recently updated then 2.1-b and 2.1-a is the oldest, the order would be 2.1-b is
   the latest, then 2.1-a, then 2.0"
4. Exit code for a release with no change: "You decide and maintain this". main: exit 2 (a state the user must act
   on); main keeps this decision.
5. Locks pinned to a commit: "let's migrate to full versions, but let's also allow pinning to specific hashes just in
   case"
These change REQ-010's approved §2.1, §2.6 and §2.8: drafted as REQ-010 amendment 1 for the owner's approval.
Amendment 1's open points (owner's choices): a "x.y or x.y.z"; b "Letters, digits, - and ."; c "Like the others";
d "later wins, but we need to report a warning about the situation, ideally we also check if some newer version of
this dependency solves this dependency issue and mention that".
Change to amendment 1 (owner, 2026-11-20): "let's actually make it so that names can have @ and we only use the last
one to determine version and make it so that versions cannot have it".
Names ending in a version-shaped `@`-part (e.g. `team@2.0`): allowed. Owner: "I would allow them, because I would
imagine there is a case where it's needed for some stupid reason and just common sense should be enough to have
sensible naming, but would not block any unexpected stupid situations".
Amendment 1 approved (owner, 2026-11-20): "Approve".
After the REQ-010 re-map (owner's choices): never-released template shows "unreleased"; a version and a commit pin
clashing: "Same as versions"; a downgrade: "Risk mark in the plan". Recorded as REQ-010 items f-h.

## The 0.8 plan (`ctxm/plans/v0.8.md`, planner run v0.8-plan)
main's decisions within the sets (main keeps them):
- D5/Q7: a release with no change exits 1, not 2; exit 2 keeps its one meaning ("conflicts left", contract word
  `conflicts-left`). REQ-010 A1.5 updated.
- D8/Q3: the draft holds per-template pins (`draft add coding@2.1-a`, `--commit`), as "applying" includes the draft.
- D8/Q4: the version list is `ctxm show <template>`, one version `ctxm show <template>@<version>`.
Waiting for the owner: D1 (flake pins), D2, D3/Q6, D4, D6/Q2, D7/Q1, Q5.
The owner on the plan's open decisions and the behaviour names: "Take suggestions". Recorded as:
- D1: cargo-audit 0.22.1 (`--no-fetch`), osv-scanner 2.3.3 offline for npm; advisory data `rustsec/advisory-db` and
  `github/advisory-database` as `flake = false` inputs pinned in `flake.lock`; refresh only by
  `scripts/update-advisories.sh` at each release start and before each RC; `pkgs.chromium` 155.0.8059.39
  (x86_64-linux, aarch64-linux); Chromium and the advisory data outside the default dev shell. An old database does
  not fail the audit (no threshold was suggested); the audit prints its date.
- D2: a budget stop exits 1 with `error: <script/step> stopped: over its budget of <n>s`.
- D3/Q6: `ctxm draft set-var <name>=<value>`, `ctxm draft remove-var <name>`, a `values:` line, porcelain kind
  `draft-value`; they behave like the other draft edits (no `--dry-run`, no identifier; no suggestion was made, main
  took the siblings' form the planner's D3 copies).
- D4: the porcelain kinds and words as listed in the plan; `library status` exits 0 when it read the library.
- Q2: releasing a template whose versionless link names a never-released template is refused, naming it.
- Q1/D7: `apply` and `draft add` of a never-released template refuse, naming `ctxm template release` and
  `--commit <id>`; a 0.7 lock's first update pins such templates to the current library commit; the commit pin is
  `--commit <id>` on apply, update and draft add.
- Q5: `--var` values join the draft's values for the plan, its identifier and the lock; `apply` never writes
  `draft.toml`.
- Behaviours: the doc maps' proposed names approved, added to REQ-010 and REQ-011.
Open: the `wiki/pages/` root at 10 items (not answered; blocks nothing).

## 1B build tools (2026-11-20)
The owner, asked whether the npm advisory database may be built with `pkgs.jq` 1.8.2 and `pkgs.zip` 3.0 (build-only,
inside the `npmAdvisories` sandbox) or with Node instead of jq: "Yes, jq and zip".
main on 1B inspection finding 2: network-security rule 13 wins over the plan's "probes" wording; 1B gets a saved check
that the default shell stays light (proposal `default-shell-light-check` placed into 1B).

## 1A inspection, main's decisions (2026-11-20)
- Entering the dev shell stays outside the budget (first downloads are large; documented), decision 3.
- `CTXM_STEP_BUDGET_SECONDS` kept: one value for all steps, as the acceptance needs, decision 4.
- A step over its budget may print its stop line and then `check.sh`'s existing `error: <n> step(s) failed`
  summary, decision 5.
- The 300 s default for a whole `check.sh` run stays (nix rule 7's default); a run that keeps hitting it goes to the
  owner, decision 6.
- Decision 2 (a KILL or group kill not reaching the run) and findings 1-11 go to problem-solver as round 2 before
  merge, because finding 1 (scripts stopped on a terminal) and decision 2 affect every daily run.
- Decision 1 (`install.sh` budget) goes to the owner.
1A decision 1: `install.sh` budget: owner "Keep it an exception" (recorded in REQ-012).

## Migrating sling-defender and turn-defender (2026-11-21)
- The owner: "Are we ready to migrate sling-defender and turn-defender?" main: sling-defender ready (v0.11.0
  tagged, clean); turn-defender mid-0.9 with uncommitted files; the game templates not yet checked against either.
- The owner: "Draft both". main made a draft in each (`game-code`, `nix`, own `CLAUDE.md` Project section with an
  archive line), at library commit 907e900. Setting the wiki values by hand in `.ctxm/draft/draft.toml` was refused
  by the permission check; the drafts use the template defaults (`ctxm/wiki`) until the owner decides.

## 1C review, main's decision (2026-11-21)
- Reviewer finding 1 (no saved test for the audit's escaping and no-answer refusals): blocking. Network-security rule
  13: "A boundary change without such a test is not done." 1C round 2 adds saved tests for `scripts/audit/findings.mjs`
  run by `scripts/test.sh` (the proposal `script-node-test-layer`, placed into 1C). Node is already in the dev shell.

## The 5 known vulnerabilities (2026-11-21)
Asked how to handle libz-sys 1.1.29 (RUSTSEC-2026-0544, -0418), pulldown-cmark 0.13.4 (RUSTSEC-2026-0414, -0433) and
happy-dom 21.0.1 (dev; GHSA-834v-8h66-3h79), the owner: "Upgrade all three". main: one task
`REQ-012-1H-advisory-upgrades`, one commit per package; the exact versions go to the owner before merge.
Open, later: whether `unsound` warnings fail the audit; whether an accepted-advisory list is wanted.
- The owner on main's three points: "1. lets accept 800 2. We can leave old branches with releases and switch to main
  workflow 3. let's save those changes into some fallback place and use only the fresh one".
  main: both games now on `main` (turn-defender's `main` fast-forwarded to `release/0.9`, 4 commits; the release
  branches stay as they are); the old CLAUDE.md, agents and rules moved with `git mv` to `agents/pre-templates/`
  with a README (uncommitted). ctxm 0.7 cannot give `--var` to a draft apply, so the wiki path is still the default
  `ctxm/wiki/`; dry runs: sling-defender plan 61f743f8…, turn-defender plan 8892c702…, each with 2 code-running
  changes (the guard hook, `.claude/settings.json`).
Exact versions shown (libz-sys 1.1.29 -> 1.1.33 with bundled zlib 1.3.2 -> 1.4; pulldown-cmark 0.13.4 -> 0.13.6;
happy-dom 21.0.1 -> 21.0.4, `web/package.json` range `^21.0.4`): the owner, "Approve versions".
1C inspection round 1 (main): findings 1 and 2 blocking; finding 5 (refresh not all-or-nothing, not bound to the lock
read) fixed in round 2 too (network-security rule 11, CLI rule 10); finding 10: the new `scripts/lib/advisories.sh`
beside 1D is accepted (a new file, no shared file edited).
- The owner: "Yes, move and apply". Each game's wiki moved to `ctxm/wiki/` (references, the wiki check and its
  800-word limit updated; a short `ctxm/wiki/README.md` added); the own Project sections updated to the new path,
  which changed the plan identifiers (sling 3bddb94b…, turn 8209893f…); both applied (22 managed files each); the
  wiki group passes in both. Committed: sling-defender 42af9aff, turn-defender 0d106026 (no remotes).

## Replan (owner, 2026-11-21)
After main relayed the hand-over of AD-REQ-009 from the "Template metrics tracking setup" session and asked whether
this session should run it ahead of 0.8 items, the owner: "Let's do whole replanning based on all the stuff that
joined recently". main: planner run `v0.8-replan` over the v0.8 plan's state, AD-REQ-009 (its plan and decisions),
the merged follow-ups (1G, 1H) and the saved proposals; REQ-013 stays parked. 1C and 1D finish their reviews meanwhile.
1C inspection round 2 (main): the rest of finding 2 (no saved test for `scripts/audit.sh`'s own rules: tool
isolation, the controls, the shell check, the two no-answer refusals) stays blocking under rule 13 and goes into 1C's
round 3 (the last), not a separate item. N8 (scope reaches `scripts/test.sh` and `tests-and-tags.md`) is accepted.
Replan saved as `ctxm/plans/v0.8.md` (planner run `v0.8-replan`); main answered Q-M1 to Q-M5 in the plan. Placed
proposals deleted (13); the rest wait in `ctxm/proposals/` with the plan's questions Q-O1 to Q-O9 for the owner.

## 1L inspection (main, 2026-11-21)
The inspector found that `unapply --template`'s review can say "kept as it is; no longer managed" for a file a
template that stays still holds (a case 0.7 already had). main: a defect against REQ-009 (the review says something
false); 1L's round 2 (problem-solver) first reproduces it end to end; if it reproduces, the review reads the history
after the plan, as the draft's apply review does, with a saved regression test. If it does not reproduce, only the
false comment goes.

## Plan questions, first four (owner, 2026-11-22)
- Q-O7 (cleanupPeriodDays): "No, keep the date".
- Q-O8 (back-fill range): "We don't need to back-fill. Let's just start gathering metrics from now on". This drops
  the back-fill the owner chose on 2026-11-21 ("With 0.8, back-fill") and with it AD-REQ-009's Leader baseline (group
  D) and the dated chain's reason (M10). main: an amendment to the library's REQ-009 for the owner, then the planner
  re-sorts the AD items; until then no AD-D item starts and 1I no longer has to hurry.
- Q-O2 (browser listener): "Pipe, not a port" and "setpriv (util-linux)" (both).
- Q-O3 (terminal tool): "Add it" (`script` from util-linux, with setpriv).
Plan questions, next four (owner, 2026-11-22): Q-O5a unsound warnings: "Warn only". Q-O1 slimmer audit shell: "Keep as
is". Q-O4 coreutils listed in the dev shell: "Yes, list it". Q-O6: "Raise requirements" (Cargo.toml requires
libz-sys >= 1.1.33 and pulldown-cmark >= 0.13.6; no upgrade script).
Last plan questions (owner, 2026-11-22): Q-O5b accepted-advisory list: "Add a list". Q-O5c/d (minimum record count;
date from the data): "you decide"; main: no minimum (the refresh's before/after counts and the audit's controls stay
the guard); the printed date comes from the data (the newest advisory's own date), in item 2G. Held-file wording for
`unapply --template`: "Same as update". Q-O9 wiki root at 10 items: "Nest an area" (librarian, W1).

## util-linux in the dev shell (owner, 2026-11-22)
Shown that full util-linux on the shell's PATH hides the host's programs of the same names (setuid `mount`, `umount`,
`chsh` then fail inside the shell and a direnv terminal) and adds 17 store paths (41 MiB), while `util-linuxMinimal`
has `setpriv` and `script` too and adds 5 paths (9 MiB), the owner chose "Minimal, by path only": util-linuxMinimal,
not on PATH; scripts get `setpriv` and `script` as store paths, as with Chromium.
1Q (the refresh's offline defect): asked whether the refresh may call a read-only `git ls-remote` to the two
advisory repositories on GitHub (a second network call to the same upstreams), the owner: "Yes, git ls-remote".
Correction for the owner (main, 2026-11-22): when asking about `git ls-remote`, main passed on the problem-solver's
"no user git config"; the inspector found that the checkout's own `.git/config` and git variables in the environment
were still read. 1Q's round 2 isolates the call fully, with tests.

## After W1 (owner, 2026-11-22)
- The own layer's rule 5 path (glossary moved to `wiki/pages/architecture/glossary/`): shown the draft and the plan
  5fae126e…865 (one file modified, no code-running change), the owner: "Yes, apply". Applied.
- ADR-012 and ADR-001 rule lines in the wiki: "Follow CLAUDE.md" (the librarian rewrites both, noting them superseded).
- Proxy support for the advisory refresh: "No, direct only".

## 3A's readings (main, 2026-11-22, within REQ-010 amendment 1)
- A text whose last `@`-part does not parse as a version is a whole name (`team@core`, `coding@2.0-`, `coding@`), so a
  template with `@` in its name can be written without a version; a version-shaped last part is always the version
  (A1.1). Read from the owner's "we only use the last one to determine version" and "would not block any unexpected
  stupid situations". 4E's abuse case "`coding@2.0@x` refused as a malformed version" becomes "refused as a template
  that does not exist".
- Kept as safe defaults (no owner word against them): ASCII letters and digits only; no leading zero; at most 64
  characters; no empty suffix part; `.lock` refused in any case; the suffix starts at the first `-`; equal numbers in
  the same second list the later text first; `2.1` and `2.1.0` are two versions (3E decides a release of one beside
  the other).
- For the owner (proposal): refuse at creation a template name git cannot use in a tag (3A decision 7).

## 3B merged (2026-11-22): a question for the owner
- Q-O11 (main to the owner, open): 3B's fix makes every release a new commit, so a plan made before any ctxm release is
  refused as stale. A tag someone makes by hand outside ctxm (`git tag coding@2.1`) moves nothing, so a plan made
  before it still passes: a template planned with its link written as `coding@2.0` can then be released after
  `coding@2.1` was tagged by hand. Accept this limit (documented), or should the release also check, at the moment of
  writing, that no newer release of a linked template appeared since the plan?
- Q-O11 answered (owner, 2026-11-22): "Accept the limit". A tag made by hand outside ctxm moves no identifier; the
  limit is documented (3E states it in the trait doc as `writes.md` does), and no write-time check is added.

## Hidden characters in the wiki and docs (2026-11-22)
- main to the owner: 2F's check refuses raw hidden characters (bidi controls, zero-width characters, a BOM) in the
  code folders; the inspector found a raw bidi control in `wiki/pages/development/web/gotchas.md:20`. Should the check
  also cover the wiki and `docs/`? Owner: "Yes, add them". Placed in 2F's fix round 1 (proposal
  `hidden-characters-in-docs`).

## 2J submitted (2026-11-22): for the owner
- Q-O14 (main to the owner, open): the browser check now talks to Chromium over a pipe and starts the browser and
  `ctxm serve` through the flake's `setpriv`, so a KILL of the check ends them. One window stays: `setpriv` arms that
  only once it runs, so a KILL about 2-3 ms after a `ctxm serve` starts can leave that server listening on loopback
  (11 of 30 at 2 ms, 2 of 30 at 3 ms, 0 at other delays; a browser left that way ends itself ~0.65 s later). Closing
  it needs a new program exported by path from `nix/` (a shell that checks its parent before running the child), or
  a product change (`ctxm serve` ends when it cannot print its address: proposal `serve-ends-on-closed-pipe`). Accept
  the limit (documented), or which way?
- Information: "no listening socket at all" holds for TCP; Chromium keeps one unix socket (`SingletonSocket`) in the
  check's mode-700 temporary folder, with no switch to turn it off. main accepted it within REQ-012 (every other
  listener is refused).
- Information: the worker's KILL probes left 30 folders `/tmp/ctxm-browser-*` (mode 700, the owner's user, made
  17:58-18:15 today; nothing runs in them). The worker's removal was refused by a safety check; main leaves them for
  the owner to remove.
- Q-O14 answered (owner, "Accept the limit"): the early-KILL window of setpriv's children stays a documented limit
  of the browser check; no new program by path, no change to `ctxm serve` for it in 0.8 (proposals
  `early-kill-window`, `serve-ends-on-closed-pipe` stay for later).

## 2F merged (2026-11-27): for the owner
- Information and a question (Q-O15, open, not blocking): the new hidden-character check passes today's tree. The
  archive `agents/tester/` (before the templates; "add nothing") holds raw hidden characters (bidi or zero-width) in
  6 files, 7 places, among them runnable `.mjs` and `.sh`. No check reads the archive. Leave the archive as it is, or
  replace them by their escapes (a change to the archive)?

## Models (2026-11-27)
- Owner: "we are using too much fable. let's temporarily switch over our agents to opus instead of fable and next
  week limit revert". main: the two roles on Fable (`inspector`, `foundation-worker`, both managed files written by
  the templates) are started on Opus by main's per-call model choice; no file changes, so no ctxm draft. Back to the
  files' models next week, from 2026-12-04. The worker already running on Fable (2G) finishes on Fable.
- Owner (2026-11-27): "next week limit is tomorrow 6pm". The revert is from 2026-11-28 18:00 (the usage week resets
  then), not 2026-12-04.

## 3F inspected (2026-11-27): Q-O18
- Q-O18 (main to the owner, open; to settle before 3I, the `library status` command): what the library status does
  when one template cannot be read. Today the whole status ends with that template's error (exit 1 once 3I exists).
  The inspector: "An unreleased draft with a TOML typo, which is exactly the unfinished work §1.2 is about, hides
  every warning of the library." "The alternative, listing the broken template and going on, needs a fourth fixed word
  that the doc map does not have." The status already goes past a missing version, a link to an unreleased template
  and a link to a template that does not exist; it stops on invalid TOML and a refused link name. Keep it ending, or
  list the broken template with a new word and go on?
- Also told: under main's decision 1 (unversioned = releasing now would change a file), a template whose versionless
  link's target gained a release shows as unversioned; the fix round makes its line say why.
- Q-O18 answered (owner, 2026-11-27): "List and go on". The library status lists a template it cannot read under a new
  fixed word and goes on with the others, instead of ending. Main: the new word enters with this answer (the doc map
  gains it); it goes into 3F's fix round 1 and reaches 3I's command and its exit code.

## T-2 passed (2026-11-27): information, and Q-O19
- T-2 (milestone 2) passed on ab49ab3c with 2 minor defects (unapply refusals), now a fix item.
- Q-O19 (main to the owner, open; security, not blocking 0.8's checks today): the tester's one real advisory refresh,
  in a scratch clone, found in the newest data: "The new data flags `url 2.5.8 RUSTSEC-2026-0592` in ctxm's own
  Cargo.lock. The audit then fails, naming package, version and advisory." "The committed flake.lock data is older and
  passes." Refreshing the advisory data in a change of its own would make the audit fail until `url` is upgraded; a
  dependency bump and a refresh are the owner's. Refresh and upgrade `url` now, or accept it in the list with a reason?
- Also: a real refresh took 4m07 of its 300 s budget with nothing cached.
- Q-O19 answered (owner, 2026-11-27): "Accept with reason". Main: an accepted entry must match a finding of the data
  the audit reads (Q-M7: an unmatched entry fails), so it lands together with an advisory refresh in a change of its
  own. A problem-solver drafts both in a scratch clone (the refresh, the advisory's facts, whether ctxm reaches the
  affected code, the entry and its reason); main shows the owner the reason and the refresh before anything lands.
- Q-O19 draft ready (2026-11-27, `ctxm/tmp/v0.8-accept-url-advisory/report.md`): RUSTSEC-2026-0592, `url` <= 2.5.8,
  a stack overflow in `Url::origin`/`quirks::origin` on nested `blob:` URLs (denial of service); patched in 2.5.9.
  Only git2 0.20.4 pulls `url` in; neither ctxm nor git2 calls the affected functions. Drafted entry reason (140
  characters): "Only git2 pulls url in; neither ctxm nor git2 calls Url::origin or quirks::origin, the affected functions.
  Owner, Q-O19: Accept with reason." It lands with the advisory refresh (only the two advisory inputs of `flake.lock`
  move) in one change. Also told: `url` 2.5.9 is within git2's requirement and would clear it without an entry
  (`url` and `form_urlencoded` move). Waiting for the owner's yes to land it.

## Delegation (owner, 2026-11-27)
- Owner: "do what you deem optimal for this release and later create a report on it. Do this instead of asking".
- Main: from here to the end of release 0.8, main decides the open questions and the cases the request sets did not
  foresee itself, records each in `ctxm/main/decisions-0.8.md` with its reason, and writes the report on them for the
  owner at the RC. The security rules and the project's rules still hold; a decision that would change an approved
  requirement is taken the smallest way that meets the requirement.
- Decided now (each in `ctxm/main/decisions-0.8.md`): Q-O19 (upgrade `url` to 2.5.9 with the advisory refresh, no
  accepted entry), Q-O17 and Q-O16 (AD-B3), Q-O12 (keep a record of counted calls), Q-O15 (escape the archive's raw
  hidden characters and let the check read the archive).
