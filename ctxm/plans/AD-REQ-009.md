# Plan AD-REQ-009: metrics for comparing template setups

Planner run `AD-REQ-009-plan` (2026-11-21), saved by main as written. Request set: the library's
`/home/adam/projects/ai-directives/main/requests/REQ-009-setup-metrics/request.md` (approved 2026-11-21) and its
`doc-map.md`. Two repositories: **L** the library (`/home/adam/projects/ai-directives/ctxm/<template>/`, kept in
step with the ctxm store `~/.local/share/ctxm/library`, fragments, `template.toml`, HEAD `907e900`; the two `ctxm/`
trees match file for file today); **P** context-manager (managed files change only through `ctxm update`). Not in the
release format: it is the library's set and no 0.8 milestone depends on it.

## Before items start

### Owner (main brings these; the plan never settles them)
- **O1. The collector's language and tool. Blocks A1, A3, A5, C1.** (a) bash + jq: small, in nixpkgs, the ctxm guard
  already uses jq when present. (b) Python: a bigger tool in every project's flake. (c) A `ctxm` subcommand in Rust:
  no project tool (ctxm is the host-installed exception in nix rule 1), reads `.ctxm/` natively; but a
  context-manager request set with new behaviours, flags and exit codes (the owner's), and it needs the `cli` crate,
  which 0.8 holds through milestone 4, so it starts after 0.8, close to when 0.8's transcripts expire. The planner
  leans to (a); the plan assumes (a); another answer replans groups A and B.
- **O2. A toolchain for the library. Blocks A1.** The library has no flake and no checks. Proposed: a root
  `flake.nix` in ai-directives (bash, jq, shellcheck), pinned to `nixos-26.05` like context-manager. A new flake and
  its tools are the owner's (nix rules 3, 9).
- **O3. jq in context-manager's default dev shell. Blocks C1.** Only if O1 is (a). Today jq is used only inside the
  advisory build derivation.
- **O4. Back-filling 0.1-0.7 from `records/` as the "Leader" setup. Blocks group D.** Also: collect 0.6/0.7's
  transcripts, which still exist? Real token numbers for the Leader setup, which `records/` cannot give; the oldest
  are from 2026-11-12 and expire around 2026-12-12. Beyond the set, which says "from its `records/`".
- **O5. Transcript retention, for information; blocks nothing.** The oldest 0.8 transcripts (2026-11-20) are deleted
  around 2026-12-20 under the default `cleanupPeriodDays`; C6 must run before then. The owner may raise
  `cleanupPeriodDays` in their own settings; no agent touches it.
- **O6. Main's own sessions. Blocks A5's row rules.** Main's sessions are no task, yet likely the largest cost. Record
  them, one line per session with role `main`? The planner leans to yes.
- **O7. Game migrations against the store, ordering.** B5 moves the store past `907e900`; the games' drafts and plans
  61f743f8 (sling-defender) and 8892c702 (turn-defender) were made against `907e900`. To check: is a plan identifier
  tied to the library commit? If so, apply the games first, or re-show their plans after B5.

### Main (decide within the set, or take to the owner)
- **M1. Who writes the `Findings:` line.** Inspector and reviewer; release-tester too (`Findings: <defects> blocking,
  0 nits`) only if main says yes; then `release-tester.md` joins A6's scope.
- **M2. The collector and CLI rules 7-9.** `--dry-run` prints how many lines it would add and to which files; a real
  run writes all or nothing without a question, because main reads `git diff ctxm/metrics/` before committing and
  requirement 5 approved the write.
- **M3. Roll-up name.** One roll-up per plan, `ctxm/metrics/<plan>.md`; with release-planning `v<x.y>`.
- **M4. Behaviours.** The plan touches none; `collect metrics` and `compare setups` would need the owner through the
  set.
- **M5. Where the collector lives.** Shipped by agents-base as a managed, read-only file:
  `.claude/scripts/collect-metrics.sh`, helpers under `.claude/scripts/metrics/`. The comparison command only in the
  library (`ai-directives/scripts/compare-setups.sh`), run in the library's dev shell. A project wraps the collector
  in its own script (C4).

## How this fits around 0.8
- Files: no item touches `crates/`, `web/`, `tests/`, `scripts/lib/**`, `scripts/audit*`,
  `scripts/update-advisories.sh`, `scripts/browser*` or any wiki page 1C or 1D changes. In P only new
  `scripts/metrics.sh`, `docs/scripts.md` (shared; a merge keeps both sides), `flake.nix`/`flake.lock` (C1) and
  `ctxm/metrics/`.
- The flake: one flake item at a time (v0.8 ground rules). C1 starts only when no 0.8 item touching `flake.nix`,
  `flake.lock` or `web/package-lock.json` is in flight (today `REQ-012-1H-advisory-upgrades`).
- Worker count: at most 3 across both repositories; today 1C, 1D, 1H fill it.
- `ctxm update` (C3): changes managed files no 0.8 item edits; main runs it when no agent is running, right after a
  merge. From then on inspector and reviewer write the `Findings:` line; main runs the collector after each 0.8 merge
  and before 0.8's RC; 0.8's RC record takes its numbers from `ctxm/metrics/v0.8.md`. `ctxm/plans/v0.8.md` needs no
  change.
- Wiki (group E) after 0.8 is released.
- REQ-013 (parked): if approved, its template-text items and A6 must not run at the same time (both edit agents-base
  and release-planning role files and `CLAUDE.md`).

## Working in the library
- Each library item in its own worktree of `/home/adam/projects/ai-directives`, branch = task name from the library's
  `main`, commits `<task-name>: …`; main merges and pushes to the library's `origin`. Workspaces stay in
  context-manager's `ctxm/tmp/<task-name>/`.
- The library's minimal check is A3's `scripts/check.sh` once merged; before that, entering A1's dev shell.
- Fixtures: only synthetic transcripts; no real transcript content in the library, a fixture, a snapshot or a report
  (network-security rule 8). Real transcripts are read only for numbers, record kinds and key names; submissions quote
  numbers only.

## Group A: on a scratch project, the collector writes one numbers-only line per agent run
Demo: synthetic transcripts → one `tasks.csv` line per finished run, tokens equal the transcript's sums; a second run
adds nothing; a compacted run shows its compactions and keeps its earlier usage; a grep finds no prompt, file or
report text.

**A1 foundation-worker: the library's dev shell** (`AD-REQ-009-A1-library-flake`). A pinned dev shell with the tools
O1 and O2 approve. after: O1, O2. scope: `ai-directives/flake.nix`, `flake.lock`, the toolchain line of
`ai-directives/README.md`. **boundary: yes** (inputs nixpkgs; authority the lock hashes and the owner's approval;
abuse: an input whose content differs from its locked hash is refused, probed in a scratch copy; the shell holds only
the approved tools). Behaviours none, CLI none. done when: `nix develop` enters from a clean checkout; a comment says
why each tool is there; the submission states the channel and each tool's version. read:
`wiki/pages/architecture/toolchain/README.md` (pinning model).

**A2 inspector ∥ reviewer** on A1.

**A3 foundation-worker: the library's check and a maker of synthetic transcripts** (`AD-REQ-009-A3-library-check`).
A minimal check (shellcheck plus the metrics tests, within a budget, nix rule 7) and a helper that builds synthetic
transcripts with the real layout: session file, `<session>/subagents/agent-*.jsonl` with `.meta.json`, task name in
the first prompt, usage where one API call spans several records, `compact_boundary`, unfinished runs, runs without a
task name. after: A2. scope: `ai-directives/scripts/check.sh`, `scripts/lib/**`, `tests/metrics/support/**`,
`tests/metrics/fixtures/**`. boundary: no. done when: the check passes from a plain shell and inside the dev shell; no
fixture value copied from a real transcript (the submission names the key names mirrored); extension note on adding
a transcript shape. read: `wiki/pages/development/script-budgets/README.md`, `wiki/pages/testing/helper-tools.md`.

**A4 inspector ∥ reviewer** on A3.

**A5 foundation-worker: the collector, task lines** (`AD-REQ-009-A5-collector-tasks`). Transcripts →
`ctxm/metrics/tasks.csv` (requirements 1-3, 5, first three acceptance bullets): one line per finished agent run;
input, output, cache-read, cache-write tokens each summed on its own; model, effort, start, end, wall time,
compactions; the fingerprint (project, library commit, applied templates, each role's model and effort). Sets the
pattern for B1 and B3. after: A4, O6, M2. scope: `ai-directives/ctxm/agents-base/.claude/scripts/collect-metrics.sh`,
`.claude/scripts/metrics/**`, `ai-directives/tests/metrics/collector/**`, `ai-directives/docs/metrics-format.md`
(new). **boundary: yes** (reads files outside the project holding everything said; task names from prompt text).
Inputs: transcripts and `.meta.json`, the first prompt's task name, `.ctxm/` and `.claude/agents/*.md` as of a commit,
git history. Authority: the local collector run by main; transcripts only provide numbers. Abuse cases: a
secret-like string and a CSV/formula payload (comma, quote, newline, leading `=`) in the task-name position → refused,
none appears under `ctxm/metrics/`; a task or plan name with `..` or `/` → refused, nothing written outside; a
symlink in the transcript folder pointing out, and a symlinked `ctxm/metrics/` or `tasks.csv` → refused, nothing
written; malformed, truncated or oversize JSON line → fails closed or skips with a count on stderr, never a partial
write; model or effort with control characters → refused; an interrupted run writes nothing; a grep of
`ctxm/metrics/` for every fixture text value finds only allowed fields. Behaviours none (M4). CLI: exit codes 0 and 1;
no machine-readable kinds; flags: project folder, transcript folder, `--dry-run`; more goes back to main. caselist:
yes. done when: each API call counted once (one run today: 226 assistant records for 115 message ids); an unfinished
run is not written, a later run writes it; a run without a valid task name is not written and counted on stderr; a
second run adds nothing; compactions counted from `compact_boundary`, earlier usage kept; the fingerprint is the one in
force when the task ran (lock and agent files as of the task's start in git, model from the transcript's metadata); a
read-only probe answers whether a compaction's own summary tokens appear (numbers only, into the submission and
`metrics-format.md`); `metrics-format.md` defines columns, meanings and fixed words once, tests check the header
against it; **new space** `ctxm/metrics/tasks.csv`; extension note on adding a metric without reordering columns.
read: `wiki/pages/development/git-work/worktrees.md`, `wiki/pages/glossary/process-terms.md`.

**A6 standard-worker: the template text** (`AD-REQ-009-A6-template-text`). agents-base `CLAUDE.md`: main runs the
collector after each merge (through the project's script if it has one) and commits `ctxm/metrics/`.
release-planning `CLAUDE.md`: also before each RC; the RC record's numbers come from the roll-up. agents-base
`inspector.md`, `reviewer.md` (and `release-tester.md` if M1 says so): the report ends with
`Findings: <n> blocking, <m> nits`. agents-base `ctxm/README.md`: the `metrics/` line. Requirements 3-5. after: O1,
M1, M3, M5; alongside A1-A5. scope: `ai-directives/ctxm/agents-base/{CLAUDE.md, ctxm/README.md,
.claude/agents/inspector.md, .claude/agents/reviewer.md}`, `ai-directives/ctxm/release-planning/CLAUDE.md`,
`release-planning/.claude/agents/release-tester.md` only if M1 says yes. Trivial (text only): inspector may be
skipped, reviewer runs. boundary: no. done when: the words follow the set; no role-file section duplicated when
agents-base and release-planning are drafted together on a scratch project (`ctxm draft show`, read-only).

**A7 reviewer** on A6 (inspector optional).

## Group B: roll-ups and the comparison, published to the store
Demo: `ctxm/metrics/<plan>.md` with per-item and per-plan numbers and the fingerprint; the library command shows two
scratch projects side by side; the store holds the new templates and `ctxm apply` gives a scratch project the
collector.

**B1 standard-worker: the collector, roll-ups** (`AD-REQ-009-B1-collector-rollups`, per A5's extension note).
Rewrites `ctxm/metrics/<plan>.md` from `tasks.csv`, git and `ctxm/` with the fingerprint (requirements 2, 4): flow,
review (from `Findings:` lines, by role), escapes, owner effort, product. **Stop rule:** a number with no reliable
source comes back to main with what is missing, never solved by a new report line. after: A5 merged. scope:
`ai-directives/ctxm/agents-base/.claude/scripts/metrics/**` (roll-up modules), the call line in
`collect-metrics.sh`, `ai-directives/tests/metrics/rollup/**`, the roll-up part of `metrics-format.md`.
**boundary: yes** (as A5; abuse: a `Findings:` line with text or extra fields counts and copies nothing; a plan name
with `..` writes nothing; the roll-up holds no text beyond allowed fields). CLI: no new exit code, kind or flag. done
when: rewriting twice gives the same bytes; each figure equals the sum of its `tasks.csv` lines on a fixture project;
**new space** `ctxm/metrics/<plan>.md`; the submission lists metrics returned under the stop rule. read:
`wiki/pages/testing/tiers.md`, `wiki/pages/glossary/process-terms.md`.

**B2 inspector ∥ reviewer** on B1.

**B3 foundation-worker: the comparison command in the library** (`AD-REQ-009-B3-compare-setups`). Reads given
projects' `ctxm/metrics/`, shows setups side by side per item: cost, rounds, escaped defects, owner questions
(requirement 6, fourth acceptance bullet). after: B1 merged. scope: `ai-directives/scripts/compare-setups.sh`,
`scripts/compare/**`, `tests/metrics/compare/**`, `docs/compare-setups.md`. **boundary: yes** (paths from the user,
other projects' files; writes nothing; abuse: control or escape characters printed escaped; a header not matching
`metrics-format.md` refused, naming the file; a `ctxm/metrics/` symlinked outside its project refused; oversize file
refused; nothing written). CLI: exit codes 0 and 1; flags: project paths and `--help`. Behaviours none (M4). done
when: two scratch projects with different fingerprints side by side per item; `--help` and `docs/compare-setups.md`
from one source, or a test compares them (cli rule 1).

**B4 inspector ∥ reviewer** on B3.

**B5 main: publish to the store and check on a scratch project** (as REQ-008, library commit `57a6956`). After A7,
B2, B4 merged. Show the owner the library diff, collector files marked code-running (network-security rule 10); add
the new fragments and `template.toml` entries to agents-base in the store, carry the changed text over; mind O7.
done when: `diff -r ai-directives/ctxm ~/.local/share/ctxm/library/local/fragments` shows only `.gitkeep`, and a
scratch project with agents-base and release-planning has `.claude/scripts/collect-metrics.sh`.

**T-B release-tester** (`AD-REQ-009-T-B`): every acceptance bullet of the set, plus the abuse cases of A5, B1, B3 and
the cases of A4 and B2, on two scratch projects with synthetic transcripts and the store's templates; delete them
afterwards.

## Group C: context-manager collects, with 0.8 back-filled
Demo: `ctxm/metrics/tasks.csv` and `ctxm/metrics/v0.8.md` committed; each 0.8 run so far is one line; re-running adds
nothing.

**C1 standard-worker: jq in the dev shell** (`AD-REQ-009-C1-flake-jq`). after: O3, and no 0.8 item touching
`flake.nix`, `flake.lock` or `web/package-lock.json` in flight (today 1H); may run before group A ends. scope:
`flake.nix`, `flake.lock`, `wiki/pages/architecture/toolchain/README.md` (dev-shell table; shared). **boundary: yes**
(nixpkgs; authority the lock and the owner's approval; abuse: `scripts/check-default-shell.sh` still passes with the
closure growing only by jq; `nix build .#ctxm` and `THIRD-PARTY-NOTICES` unchanged). done when: `scripts/check.sh`
passes; jq's version in the submission. read: `wiki/pages/architecture/toolchain/README.md`,
`wiki/pages/architecture/toolchain/default-shell-check.md`.

**C2 inspector ∥ reviewer** on C1.

**C3 main: `ctxm update` in context-manager.** After B5 and T-B. Show the owner the update plan first, collector files
marked code-running; run when no agent is running. done when: `ctxm status` shows no `modified` or `conflicted` file;
commit `main: templates updated for metrics (AD-REQ-009)`.

**C4 standard-worker: the project's metrics script** (`AD-REQ-009-C4-metrics-script`). `scripts/metrics.sh` runs the
managed collector in the dev shell within a budget (nix rules 5-7); its line in `docs/scripts.md`. after: C2, C3.
scope: `scripts/metrics.sh`, `docs/scripts.md` (shared). **boundary: yes** (reads outside the project; abuse: from a
worktree or subfolder it gives the same records or refuses, never a second set; writes nothing but `ctxm/metrics/` and
its `.cache/` log; an over-budget run stops what it started). CLI: only the collector's `--dry-run` passed through.
done when: shellcheck passes from a plain shell and inside the dev shell; `--dry-run` on today's transcripts reports
line counts only. read: `wiki/pages/development/scripts.md`, `wiki/pages/development/script-budgets/extending.md`.

**C5 inspector ∥ reviewer** on C4.

**C6 main: back-fill 0.8.** Run `scripts/metrics.sh`, read `git diff ctxm/metrics/` (numbers, task names, roles,
models, dates only), commit `main: metrics back-filled for 0.8`; before about 2026-12-20 (O5). From then on: after
each merge and before 0.8's RC.

**T-C release-tester** (`AD-REQ-009-T-C`): the set's acceptance on context-manager's real data: one line per agent run
of a finished item (e.g. `REQ-012-1A-script-budgets`), tokens equal that run's transcript sums; a second run adds
nothing; a compacted session keeps its earlier usage and its compactions are counted (if O6 adds main's sessions); no
text reaches `ctxm/metrics/`; the comparison shows context-manager beside a scratch project, or beside the Leader
back-fill if D ran; the report holds numbers and task names only.

## Group D (only if O4 is yes): the Leader baseline
D1 replanned after the owner's answer: from `records/` only, a one-off importer in this project marked setup
`leader`; with 0.6/0.7 transcripts too, the collector over them before about 2026-12-12. Tasks `AD-REQ-009-D1-…`.

## Group E: the wiki page, after 0.8 is released
Librarian batch `AD-REQ-009-docs`, from the doc map, without a `Must cover`: new `development/metrics.md` (under 600
words; **new space**; `development/` has 9 of 10 items, so it fills it); one collector line in
`development/scripts.md` (about 495 words before 1C's line; keep under 600 or split); a line in
`development/README.md`; a row in `wiki/pages/README.md`. Inputs: the group's commits and every `Docs:` line. Then
main gives the owner the summary.

## Waves (at most 3 workers across both repositories)
1. A6 and C1 (after O1, O3 and free slots); A1 after O2.
2. A3. 3. A5. 4. B1. 5. B3. 6. B5, T-B. 7. C3, then C4. 8. C6, T-C. 9. E after 0.8; D if O4 says yes.

## Findings the plan rests on
- Two copies of the template text (`ai-directives/ctxm/` and the store's fragments, plus the store-only
  `template.toml`); B5 keeps them in step.
- One API call spans several records (226 for 115 message ids in one run): a naive sum roughly doubles tokens.
- `api-request` records hold whole request bodies in `params`; never copied.
- Subagent `.meta.json` holds `agentType`, `model`, `finished`: role, model, unfinished runs.
- No separate transcript folders per worktree: subagents are under the main checkout's sessions.
- The doc map's "room for 7 more" in `development/` is out of date: 9 of 10 today.

## Main's decisions (2026-11-21)
- M1: yes, the release-tester also ends with `Findings: <defects> blocking, 0 nits` (the escapes metric then reads one
  line, like the others); `release-tester.md` joins A6's scope.
- M2, M3, M4, M5: as the plan reads them.

## Owner's decisions (2026-11-21)
- O1: "bash + jq" (option a; the plan stands as written).
- O2, the library's toolchain: "It's ok to skip where to take it from and just make it listed as a requirement that
  needs to be taken care of". No library flake; replan of what depended on it.
- O3: "Yes, add jq" (without coreutils; `dev-shell-coreutils-with-c1` stays a proposal).
- O4: "Records + transcripts" (0.1-0.7 from `records/`, plus 0.6/0.7 transcripts before about 2026-12-12).
- O6: "Yes, record them" (main's sessions, role `main`).
- O7: still open.
