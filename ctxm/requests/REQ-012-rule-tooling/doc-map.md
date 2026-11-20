# Doc map: REQ-012 tooling for the templates' rules

Checked 2026-11-20 against `scripts/`, `flake.nix`-related pages, `.claude/rules/` and the archive's tester scripts.
The behaviour glossary (`wiki/pages/glossary/behaviours.md`) is empty, so every behaviour below is proposed.

## Requirement 1: dependency audit

### Pages
- `wiki/pages/security/dependencies.md` (closest model; current, reviewed 2026-11-20). Its **Audit** bullet says the
  project has no audit command and calls it a gap against network-security rule 12. This is the page the work
  changes: it must name the script, the advisory-data source the owner picks, what fails, and how a review runs it.
  Matters when the audit script lands and when the reviewer applies rule 12.
- `wiki/pages/development/scripts.md` (current): the script table has no audit row; "When to run which" needs one.
- `wiki/pages/security/README.md` (current): its index line for `dependencies.md` says "the missing audit command";
  reword when the page changes.
- `wiki/pages/architecture/dependencies.md` (not read in depth; covers the crates, the approval rule): only touched if
  the audit adds a dependency or tool.
- `wiki/pages/architecture/toolchain.md` (current): the dev-shell table lists the tools and why; a new audit tool
  (for example `cargo-audit`, an npm audit tool) is a row there and is the owner's decision (nix rule 3).
- `wiki/pages/security/verification.md` and `wiki/pages/testing/tiers.md`: tiers says which step belongs to which
  tier; state whether the audit is minimal-tier or review-only. The request notes say the minimal check must not
  depend on the network by surprise, so this is a plan decision to record there.

### Missing
Nothing that exists today. The audit is new.

### New spaces
No new page; the audit fits in `security/dependencies.md`. If the advisory-data handling (offline cache refresh,
where it lives under `.cache/`) grows past a few lines, a short `security/audit.md` in a folder that has room
(`security/` has 4 items).

## Requirement 2: time budget and per-step timings

### Pages
- `wiki/pages/development/scripts.md` (current). Its section "Helpers, exit codes, budgets" states today's truth:
  no budget, no budget exit code, `check.sh` counts failed steps and exits 1. It must be rewritten to say the budget
  default, how to set one, the exit code for a budget stop, what is stopped, the message, and the per-step timings in
  the summary. Page is near the limit (about 590 words): moving "Helpers, exit codes, budgets" to its own page
  `development/script-budgets.md` is advisable (see New spaces).
- `docs/scripts.md` (managed by the project, not read here in full): the script table and the exit codes; the
  `covers` list of `scripts.md` includes it. Both change together.
- `wiki/pages/testing/tiers.md` (stale in one place): line "a check run should stay under 5 minutes" becomes the
  enforced budget; it also cites `.claude/rules/verification.md`, which no longer exists in `.claude/rules/`
  (the templates replaced it). `reviewed: 2026-10-12`. Matters because it is the page a worker reads for time.
- `wiki/pages/development/scripts.md` and `tiers.md` both cite `.claude/rules/verification.md` (stale): point them at
  `.claude/rules/nix.md` rule 7 and `ctxm/outlines/coding.md`'s wording.
- `wiki/pages/development/working-in-worktrees.md` (not read): the index lists it for "how long, where do logs go";
  check it for a time statement.
- Outline `ctxm/outlines/nix.md` "Scripts and the dev-shell entry" requires: exit codes including the budget stop, log
  and cache folders. This is what the new page must cover.

### Missing
Nothing today.

### New spaces
`wiki/pages/development/script-budgets.md`: the budget default and override, what a stop kills (the process group),
the exit code and message naming the step and budget, the per-step timing lines of `check.sh`, where logs go.
`development/` has 10 items, which is the folder limit: adding a page needs a merge or move (for example fold
`merge-and-check-recipes.md` or move the budget text into the existing `scripts.md` by trimming it). The librarian
will decide in the maintenance batch; the planner should not rely on a new file in that folder.

## Requirement 3: Chromium from the flake

### Pages
- `wiki/pages/architecture/toolchain.md` (stale after this work): says the real-browser check uses host
  `google-chrome` which the flake does not provide. Rewrite the Setup line and add Chromium to the dev-shell table
  and platform note (the flake lists `x86_64-linux` and `aarch64-linux`; the request says "on the platforms the
  flake supports").
- `wiki/pages/web-ui/checks/browser-check.md` (reviewed 2026-11-05, 476 words): "Driving Chrome without npm
  packages" starts "The host has `google-chrome`" and launches `google-chrome --headless=new ...`. Must change to
  the flake's browser binary. Also still correct: the DevTools steps (Node's global `WebSocket`).
- `wiki/pages/web-ui/checks/browser-drivers.md` (542 words), `browser-drivers-0-3.md`, `browser-drivers-0-6.md`,
  `browser-frame-checks.md`: describe the tester's scripts. Those scripts (`agents/tester/*.mjs`, `run-r0*.sh`,
  `probe-lib.mjs`, `m1-lib.mjs`, `m2-lib.mjs`, `m4-browser.mjs`) hard-code `google-chrome` and live in the archive
  `agents/`, where nothing may be added. The scripts the check uses after this work must live somewhere that is
  not the archive. See Gaps.
- `wiki/pages/testing/tests-and-tags.md` (line 17: "a real Chrome driven by scripts") and
  `wiki/pages/testing/helper-tools.md` (links the drivers): small wording changes.
- `wiki/pages/development/web-toolchain.md` and `docs/web-ui.md` (line 207 mentions Chrome checks): check wording.
- `wiki/pages/testing/probes/server-probes.md` (setting up and stopping the server for the browser check): not read,
  check it names no host Chrome.

### Missing
Where the browser check's driver scripts live and how a tester starts them (see Gaps). No wiki page can say this
today.

### New spaces
No page beyond the edits above. `web-ui/checks/` has 10 items (at the limit) and the open proposal
`wiki-browser-drivers-one-page` folds the three release-numbered driver pages into one. That proposal is best run
with or before this request's doc update, so the new Chromium instructions are written once.

## Behaviours
- **Touched** (from the glossary): none; the glossary has no behaviours yet.
- **New:** none proposed. All three requirements are tooling for agents and the owner (scripts, flake), not things
  a user does in one interaction with the product. If the owner wants a behaviour for "run the audit" or "run the
  checks", it would be `run-checks` (run the minimal check and read per-step results), crossing no code domain
  (`scripts/` is not a domain in the glossary table). I do not propose it.
- **Same as:** not applicable.
- Domains touched: none of the glossary's (`core`, `cli`, `server`, `library-git`, `project-fs`, `web`). The work is
  in `scripts/`, `flake.nix` and the browser-driver scripts.

## Gaps and questions for the owner
- **Gap, where the driver scripts live.** The only browser-check scripts are in the archive `agents/tester/` and call
  `google-chrome` directly; the archive takes no additions and the release-tester now works from the templates. Requirement
  3 cannot be met for the checks as run today without a live location for them (for example `scripts/` or `web/scripts/`).
  Decision for the owner or planner.
- **Gap, stale rule reference.** Several pages cite `.claude/rules/verification.md`, which no longer exists. The
  wiki's maintenance batch will repoint them; the planner need not.
- **Question, advisory data.** Offline cache or one allowed fetch (request requirement 1) is open; the page can only
  be written once chosen.
- **Question, audit tier.** Is the audit part of `scripts/check.sh` (needs advisory data present) or only a review
  step? The security page must say which.
- **Question, budget scope.** Does a script over budget also stop when called by `check.sh`, and is the exit code a
  new fixed one (the `nix.md` outline expects it listed)? `cli.md` rule 1 does not apply (scripts), so the
  code is the planner's to choose; record it in `docs/scripts.md` and the page.
- **Question, tools.** The new flake tools (audit tool, Chromium) and version pins are the owner's decision (nix
  rule 3), as the request says.
