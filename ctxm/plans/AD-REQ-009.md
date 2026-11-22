# Plan AD-REQ-009: metrics for comparing template setups

> **Superseded in part (main, 2026-11-22):** after AD-REQ-009 amendment 1 (no back-fill) the order, group D (dropped),
> M10 (dropped), C1/C2 (folded into 0.8 item 1M) and the changes to A3, A5, B1, B3, B5, C4, C6, T-B and T-C are as
> in `ctxm/plans/v0.8.md`, section "AD-REQ-009". Where the two differ, `v0.8.md` wins.

Planner run `AD-REQ-009-plan` (2026-11-21; replanned the same day after the owner's answers), saved by main as
written. Request set: the library's `/home/adam/projects/ai-directives/main/requests/REQ-009-setup-metrics/request.md`
(approved 2026-11-21, owner's answers recorded) and its `doc-map.md`.

There are two repositories:
- **L**, the library. Its files are `/home/adam/projects/ai-directives/ctxm/<template>/`, kept in step with the ctxm
  store `~/.local/share/ctxm/library`. The store holds the fragments and `template.toml`. The repository's HEAD is
  `c29281a`; the store's HEAD is `907e900`, the commit projects lock. The two `ctxm/` trees match file for file today.
- **P**, context-manager. Its managed files change only through `ctxm update`.

This plan is not in the release format: it is the library's set, and no 0.8 milestone depends on it.

## Before items start

### Owner (main brings these; the plan never settles them)
- **O1 answered**: "bash + jq".
- **O2 answered**: no library flake. The collector's and the library scripts' tools are a stated requirement that
  each project provides from its own toolchain.
- **O3 answered**: "Yes, add jq", without coreutils (`dev-shell-coreutils-with-c1` stays a proposal). mkShell's stdenv
  already brings coreutils into the shell.
- **O4 answered**: "Records + transcripts". This is group D.
- **O5, for information; blocks nothing.** Claude Code deletes transcripts after `cleanupPeriodDays` (30 days by
  default), counted from each file's last change:

  | Transcripts on disk | Last changed | Deleted around |
  |---|---|---|
  | Oldest Leader session | 2026-11-12 | 2026-12-12 |
  | Other Leader sessions | 2026-11-14 to 2026-11-17 | 2026-12-14 to 2026-12-17 |
  | Oldest 0.8 sessions | 2026-11-20 or later | 2026-12-20 or later |

  D3 collects all of them. The owner may raise `cleanupPeriodDays` in their own settings. No agent touches it.
- **O6 answered**: "Yes, record them" (main's sessions, role `main`). The rules are in A5.
- **O7, game migrations against the store, and ordering.** B5 moves the store past `907e900`, while the games'
  drafts and plans (61f743f8 sling-defender, 8892c702 turn-defender) were made against `907e900`. Since the first
  plan, `ctxm/main/progress.md` records both migrations as done on the games' `main` (42af9aff, 0d106026). Either way,
  each game gets the collector at its next `ctxm update`, and from then on needs bash and jq in its own flake: the
  owner's decision per game (nix rules 3 and 9).
- **O8 (new), insurance for 2026-12-12; blocks nothing.** The Leader runs' token numbers exist only in transcripts,
  and the first one expires around 2026-12-12. The chain that saves them is C1, A3, A5, D1, then D3 (5 work items,
  each with a review); the 0.8 items compete for the same 3 slots. Will the owner raise `cleanupPeriodDays` now, so
  that a slip in the chain costs nothing? Otherwise D3's gate on 2026-12-08 decides.
- **O9 (new), back-fill range.** The transcripts on disk reach back further than 0.6/0.7: one Leader session runs from
  2026-10-10 to 2026-11-06. The plan collects every finished Leader run still on disk (each counted once), not only
  0.6/0.7; the set says "the 0.6/0.7 transcripts still on disk". Confirm, or limit the range (a date filter, a new
  collector flag).

### Main (decide within the set, or take to the owner)
- **M1 decided yes**: the release-tester also ends with `Findings: <defects> blocking, 0 nits`; `release-tester.md`
  joins A6.
- **M2 decided as read**: `--dry-run` prints only counts; a real run writes all or nothing, without a question.
- **M3 decided as read**: one roll-up per plan, `ctxm/metrics/<plan>.md`; with release-planning `v<x.y>`.
- **M4 decided as read**: no behaviours. `collect metrics` and `compare setups` would need the owner, through the set.
- **M5 decided as read**: the collector is shipped by agents-base as managed, read-only files:
  `.claude/scripts/collect-metrics.sh` and `.claude/scripts/metrics/**`. The comparison command exists only in the
  library (`ai-directives/scripts/compare-setups.sh`). Both run in any shell that provides their listed tools; here
  context-manager's dev shell (M9).
- **M6 (new).** Leader runs recognised in the shipped collector (D1), so other projects that ran the Leader workflow
  can back-fill too. The plan leans to yes; the alternative, a one-off in P, would repeat the counting logic.
- **M7 (new).** A Leader top-level session's role word: `main` with setup `leader`. The plan leans to this.
- **M8 (new).** D3 runs the merged library collector over P before C3 has applied it to P; it writes only P's
  `ctxm/metrics/`. Network-security rule 10: main first shows the owner the collector's files at the merged library
  commit, marked code-running, and runs on the owner's go.
- **M9 (new).** The library's check (A3), tests and the comparison command (B3) run inside context-manager's dev shell:
  `nix develop /home/adam/projects/context-manager --command …` (shellcheck and bash pinned; C1 adds jq). The
  library's docs only list the tools and never name context-manager.
- **M10 (new).** Until D3 has run, the dated chain (C1, A3, A5, D1 and their reviews) takes the first free worker slot
  ahead of 0.8 items; this slows 0.8 by at most one slot at a time; main may take it to the owner.

## How this fits around 0.8
- **Files.** No item touches `crates/`, `web/`, `tests/`, `scripts/lib/**`, `scripts/audit*`,
  `scripts/update-advisories.sh`, `scripts/browser*`, or any wiki page 1C or 1D changes. In P the plan touches only the
  new `scripts/metrics.sh` and `scripts/metrics-records.sh`, `docs/scripts.md` (shared; a merge keeps both sides),
  `flake.nix`/`flake.lock` (C1) and `ctxm/metrics/`.
- **The flake.** One flake item at a time (v0.8 ground rules). 1H has merged (d3807840), and 1C and 1D do not touch
  `flake.nix`, `flake.lock` or `web/package-lock.json`: C1 can start at the first free slot.
- **Worker count**: at most 3 across both repositories. Today 1C (round 2) and 1D are in flight.
- **`ctxm update` (C3)** changes managed files no 0.8 item edits; main runs it when no agent is running, right after a
  merge. From then on inspector, reviewer and release-tester (M1) write the `Findings:` line; main runs the collector
  after each 0.8 merge and before 0.8's RC; 0.8's RC record takes its numbers from `ctxm/metrics/v0.8.md`.
  `ctxm/plans/v0.8.md` needs no change.
- **Wiki**: group E, after 0.8 is released.
- **REQ-013 (parked)**: if approved, its template-text items and A6 must not run at the same time.

## Working in the library
- **Worktrees.** Each library item in its own worktree of `/home/adam/projects/ai-directives`; branch = task name,
  cut from the library's `main`; commits `<task-name>: …`. Main merges and pushes to the library's `origin`.
  Workspaces stay in context-manager's `ctxm/tmp/<task-name>/`.
- **Tools** (M9): from context-manager's dev shell, after C1 has merged. No host tool and no run-time fetch.
- **The library's minimal check** is A3's `scripts/check.sh` once merged. Before that, the only library item is A6
  (text), checked by reading and by `ctxm draft show`.
- **Fixtures.** Only synthetic transcripts. No real transcript content in the library, a fixture, a snapshot or a
  report (network-security rule 8). Real transcripts are read only for numbers, record kinds and key names;
  submissions quote numbers only. Session titles, agent names and `.meta.json` descriptions are text, never copied.

## Group A: on a scratch project, the collector writes one numbers-only line per agent run and per main session
Demo: synthetic transcripts give one `tasks.csv` line per finished run and per closed main session, tokens equal the
transcript's sums; a second run adds nothing; a run copied into a forked session is one line; a compacted session
shows its compactions and keeps its earlier usage; a grep finds no prompt, file or report text; without jq, the
collector stops with one line naming the requirement and writes nothing.

**A1 (dropped)**, `AD-REQ-009-A1-library-flake`: no library flake (O2). The name is not reused. **A2 (dropped)**.

**A3 foundation-worker: the library's check and a maker of synthetic transcripts** (`AD-REQ-009-A3-library-check`)
- What, why: a minimal check (shellcheck plus the metrics tests, within a budget, nix rule 7) that first checks its
  listed tools (bash, jq, shellcheck) and, if one is missing, stops at once with one line naming it and runs nothing.
  A helper that builds synthetic transcripts with the real layout: a session file, and
  `<session>/subagents/agent-*.jsonl` with `.meta.json`; the task name in the first prompt; usage where one API call
  spans several records; `compact_boundary`; unfinished runs and runs without a task name; a resumed or forked session
  that copies an earlier session's records and subagent runs; a top-level session that starts with title or
  agent-name records; a session spanning a commit that applies templates.
- after: C2 (C1 merged).
- scope: `ai-directives/scripts/check.sh`, `scripts/lib/**`, `tests/metrics/support/**`, `tests/metrics/fixtures/**`,
  and the toolchain line of `ai-directives/README.md` (the tools, provided by the caller's toolchain).
- boundary: no.
- done when: the check passes inside context-manager's dev shell; from a plain shell without shellcheck it stops with
  the naming line and runs nothing; no fixture value copied from a real transcript (the submission names the key names
  mirrored); an extension note on adding a transcript shape.
- read: `wiki/pages/development/script-budgets/README.md` (the budget model); `wiki/pages/testing/helper-tools.md`
  (the helper-tool pattern).

**A4 inspector ∥ reviewer** on A3.

**A5 foundation-worker: the collector, task and session lines** (`AD-REQ-009-A5-collector-tasks`)
- What, why: transcripts become `ctxm/metrics/tasks.csv` (requirements 1-3 and 5; the first three acceptance
  bullets): one line per finished agent run, and main's session lines under the rules below; input, output,
  cache-read and cache-write tokens each summed on its own; model, effort, start, end, wall time, compactions; the
  fingerprint (project, library commit, applied templates, each role's model and effort). Sets the pattern for D1, B1
  and B3.
- Main's sessions (O6), row rules:
  - Role `main`; the task field holds the fixed word for "no task"; the line names the session id, never its title or
    agent name.
  - A line counts only the top-level session file's own API calls, never its subagents'.
  - A session is written only when closed: no record within a quiet period `metrics-format.md` fixes, so the session
    running the collector is never written.
  - Calls added later to a session that already has lines (resumed) add a line for the new calls only (append-only);
    a session's lines sum to its transcript's totals.
  - A session spanning a fingerprint change (e.g. the commit that first applied templates) gives one line per setup,
    each with the usage under it.
- Every line:
  - An API call (message id) is counted once across all of the project's transcripts, even when forked or resumed
    session files copy it.
  - A subagent run copied into several session folders (same agent id) is one line.
  - A value with no source (e.g. main's effort) is the fixed word for unknown, never a guess.
  - A run at a commit without `.ctxm/` is not written and is counted on stderr; D1 handles those.
- Tools (O2): the collector checks for bash and jq before it reads anything; if one is missing it exits 1 with one
  line naming the tool and the requirement, and writes nothing. `metrics-format.md` lists the tools once, with the
  versions tested.
- after: A4 merged, and C2. O6 and M2 settled.
- scope: `ai-directives/ctxm/agents-base/.claude/scripts/collect-metrics.sh`, `.claude/scripts/metrics/**`,
  `ai-directives/tests/metrics/collector/**`, `ai-directives/docs/metrics-format.md` (new).
- **boundary: yes.** It reads files outside the project that hold everything said, and takes task names from prompt
  text.
  - Inputs: transcripts and `.meta.json`, the first prompt's task name; session titles and agent-name records, read
    only to be skipped; `.ctxm/` and `.claude/agents/*.md` as of a commit; git history.
  - Authority: the local collector, run by main. Transcripts only provide numbers.
  - Abuse cases: a secret-like string or CSV/formula payload (comma, quote, newline, leading `=`) in the task-name
    position → refused, none of it under `ctxm/metrics/`; the same payloads in a session title or agent name → never
    copied; a task or plan name with `..` or `/` → refused, nothing written outside; a symlink in the transcript folder
    pointing out → refused, nothing written; a symlinked `ctxm/metrics/` or `tasks.csv` → refused, nothing written; a
    malformed, truncated or oversize JSON line → fails closed or skips with a count on stderr, never a partial write;
    a model or effort with control characters → refused; an interrupted run writes nothing; missing jq → refused,
    nothing written; a grep of `ctxm/metrics/` for every fixture text value finds only allowed fields.
- Behaviours: none (M4). CLI: exit codes 0 and 1, no machine-readable kinds; flags: project folder, transcript
  folder, `--dry-run`; any further flag goes back to main. caselist: yes.
- done when:
  - Each API call counted once (one run today: 226 assistant records for 115 message ids; three Leader session files
    share 341 message ids and 59 subagent runs: the fixtures copy that shape synthetically, each call and run counts
    once).
  - An unfinished run is not written; a later run writes it. A run without a valid task name is not written and is
    counted on stderr. A second run adds nothing.
  - Compactions counted from `compact_boundary`, earlier usage kept.
  - The fingerprint is the one in force when the task or session segment ran (lock and agent files as of its start in
    git, model from the transcript's metadata).
  - A read-only probe answers whether a compaction's own summary tokens appear in the transcript (numbers only, into
    the submission and `metrics-format.md`).
  - `metrics-format.md` defines the columns, meanings, fixed words (no task, unknown, `main`) and the tool requirement
    once; tests check the header against it.
  - **New space:** `ctxm/metrics/tasks.csv`.
  - Extension notes on adding a metric without reordering columns, and on adding a setup's run recognition (for D1).
- read: `wiki/pages/development/git-work/worktrees.md` (transcripts per session, not per worktree);
  `wiki/pages/glossary/process-terms.md` (task, item and main as the project names them).

**A6 standard-worker: the template text** (`AD-REQ-009-A6-template-text`)
- What, why (requirements 3-5):
  - agents-base `CLAUDE.md`: main runs the collector after each merge (through the project's script if it has one)
    and commits `ctxm/metrics/`; the requirement: the collector needs bash and jq from the project's own toolchain; a
    project without them adds them (with the nix template, a flake tool, the owner's decision).
  - release-planning `CLAUDE.md`: also before each RC; the RC record's numbers come from the roll-up.
  - agents-base `inspector.md`, `reviewer.md`: the report ends with `Findings: <n> blocking, <m> nits`.
  - release-planning `release-tester.md` (M1): ends with `Findings: <defects> blocking, 0 nits`.
  - agents-base `ctxm/README.md`: the `metrics/` line.
- after: M1, M3, M5 settled; alongside C1, A3, A5 (no shared files).
- scope: `ai-directives/ctxm/agents-base/{CLAUDE.md, ctxm/README.md, .claude/agents/inspector.md,
  .claude/agents/reviewer.md}`, `ai-directives/ctxm/release-planning/{CLAUDE.md, .claude/agents/release-tester.md}`.
- Trivial (text only): the inspector may be skipped; the reviewer runs. boundary: no.
- done when: the words follow the set; the tools named in `CLAUDE.md` are the ones A5's `metrics-format.md` lists (if
  A5 has not merged, the ones O1 names); no role-file section duplicated when agents-base and release-planning are
  drafted together on a scratch project (`ctxm draft show`, read-only).

**A7 reviewer** on A6 (inspector optional).

## Group D: the Leader baseline (O4)
Demo: P's `ctxm/metrics/tasks.csv` holds every finished Leader run and Leader session still on disk, marked setup
`leader`; P's `ctxm/metrics/v0.1.md` … `v0.7.md` hold the records' numbers; the comparison shows `leader` beside the
templates.

**D1 standard-worker: the collector recognises Leader runs** (`AD-REQ-009-D1-leader-runs`, per A5's extension note)
- What, why (M6): a run or session segment at a commit without `.ctxm/` gets setup `leader`, a fixed word in
  `metrics-format.md`. A Leader subagent run's task is its `TSK-nnn` or `DEF-nnn` id from the first prompt, never from
  the `.meta.json` description (text). Its role is the run's agent type as a plain word (worker, reviewer, tester,
  librarian). A Leader top-level session is role `main` (M7). Runs with neither id are counted on stderr, not written.
- after: A5 merged; before B1 (both edit `collect-metrics.sh`).
- scope: `ai-directives/ctxm/agents-base/.claude/scripts/metrics/**` (run recognition),
  `ai-directives/tests/metrics/collector/**` (Leader cases), the setup words in `metrics-format.md`.
- **boundary: yes.** As A5, plus: a `TSK-` id with extra characters or a payload after it → refused; an agent type with
  control characters or a comma → refused; a description holding an id and a secret-like string → only the id's shape
  counts, nothing of the description written.
- CLI: no new flag (a date filter needs O9 and main).
- done when: synthetic Leader sessions, including a fork that copies runs, give one line per run and per segment,
  marked `leader`; a session spanning the first `.ctxm/` commit splits into a `leader` line and a template line; a
  read-only `--dry-run` on P's real transcripts reports only counts per setup and the number skipped.
- read: `wiki/pages/glossary/process-terms.md` (Leader roles kept as their own words).

**D2 inspector ∥ reviewer** on D1.

**D3 main: collect P's transcripts with the library's collector.**
- After D2 merged and C2. M8: show the owner the collector at that library commit, marked code-running, run on the
  owner's go.
- Inside P's dev shell, run the library worktree's collector with the project folder set to P; read
  `git diff ctxm/metrics/` (numbers, task names, roles, models, dates only); commit
  `main: metrics collected from transcripts (AD-REQ-009, Leader and 0.8)`. This also back-fills 0.8 so far.
- **Gate: by 2026-12-08.** If D3 cannot run by then, main tells the owner at once (O8): only the owner can raise
  `cleanupPeriodDays`; without it the oldest Leader session goes around 2026-12-12.

**D4 standard-worker: the records importer** (`AD-REQ-009-D4-records-import`)
- What, why: `records/` gives rounds, defects and RCs for 0.1-0.7; the importer writes `ctxm/metrics/v0.1.md` …
  `v0.7.md` in B1's roll-up format: setup `leader`; the cost per release from D3's `leader` lines, mapping `TSK-` ids
  to releases through `records/`; the fixed word for unknown where no transcript is left. A one-off in P, kept as a
  script (clean-code rule 20).
- after: B1 merged and D3.
- scope: `scripts/metrics-records.sh` (new; re-enters the dev shell, within a budget, passes shellcheck), its line in
  `docs/scripts.md` (shared), `ctxm/metrics/v0.1.md` … `v0.7.md`.
- boundary: no (reads the repository's own archive; copies only numbers, ids, dates and fixed words).
- done when: running twice gives the same bytes; each release's rounds, defects and RCs match a count by hand on two
  releases, named in the submission; B3's command reads the files without refusal; the collector's roll-up rewrite
  leaves them untouched (B1's rule).
- read: `wiki/pages/development/scripts.md`; `records/README.md`.

**D5 inspector ∥ reviewer** on D4.

## Group B: roll-ups and the comparison, published to the store
Demo: `ctxm/metrics/<plan>.md` with per-item and per-plan numbers and the fingerprint; the library command shows two
scratch projects side by side; the store holds the new templates, and `ctxm apply` gives a scratch project the
collector and its requirement line.

**B1 standard-worker: the collector, roll-ups** (`AD-REQ-009-B1-collector-rollups`, per A5's extension note)
- What, why: rewrites `ctxm/metrics/<plan>.md` from `tasks.csv`, git and `ctxm/`, with the fingerprint (requirements 2
  and 4): flow; review (from `Findings:` lines, by role, including the release-tester's); escapes; owner effort;
  product; main's cost (main's lines over the plan's period, or returned under the stop rule if no reliable period
  exists). It rewrites only roll-ups of plans under `ctxm/plans/`; another setup's roll-up (D4's) is left as it is.
- **Stop rule:** a number with no reliable source comes back to main with what is missing, never solved by adding a
  report line.
- after: A5 and D1 merged.
- scope: `ai-directives/ctxm/agents-base/.claude/scripts/metrics/**` (roll-up modules), the call line in
  `collect-metrics.sh`, `ai-directives/tests/metrics/rollup/**`, the roll-up part of `metrics-format.md`.
- **boundary: yes.** As A5, plus: a `Findings:` line with text or extra fields counts and copies nothing; a plan name
  with `..` writes nothing; the roll-up holds no text beyond allowed fields.
- CLI: no new exit code, kind or flag.
- done when: rewriting twice gives the same bytes; each figure equals the sum of its `tasks.csv` lines on a fixture
  project; a roll-up not under `ctxm/plans/` is untouched; **new space** `ctxm/metrics/<plan>.md`; the submission
  lists metrics returned under the stop rule.
- read: `wiki/pages/testing/tiers.md`; `wiki/pages/glossary/process-terms.md`.

**B2 inspector ∥ reviewer** on B1.

**B3 foundation-worker: the comparison command in the library** (`AD-REQ-009-B3-compare-setups`)
- What, why: reads the given projects' `ctxm/metrics/` and shows setups side by side per item: cost, rounds, escaped
  defects, owner questions (requirement 6; fourth acceptance bullet). Checks its listed tools first, like A3 and A5;
  runs in any shell that provides them, here context-manager's dev shell (M9).
- after: B1 merged.
- scope: `ai-directives/scripts/compare-setups.sh`, `scripts/compare/**`, `tests/metrics/compare/**`,
  `docs/compare-setups.md` (its tool requirement included).
- **boundary: yes.** Paths from the user, other projects' files; writes nothing. Abuse: control or escape characters
  printed escaped; a header not matching `metrics-format.md` refused, naming the file; a `ctxm/metrics/` symlinked
  outside its project refused; an oversize file refused; a missing tool refused; nothing written in every case.
- CLI: exit codes 0 and 1; flags: project paths and `--help`. Behaviours: none (M4).
- done when: two scratch projects with different fingerprints side by side per item, and a `leader` roll-up in D4's
  format beside a template one; `--help` and `docs/compare-setups.md` from one source, or a test compares them (cli
  rule 1).

**B4 inspector ∥ reviewer** on B3.

**B5 main: publish to the store and check on a scratch project** (as REQ-008, library commit `57a6956`)
- After A7, B2, B4 and D2 merged. Show the owner the library diff, collector files marked code-running
  (network-security rule 10). Add the new fragments and `template.toml` entries to agents-base in the store, carry the
  changed text over; the agents-base description names the collector and its tool requirement (bash, jq, from the
  project's toolchain). Mind O7.
- done when: `diff -r ai-directives/ctxm ~/.local/share/ctxm/library/local/fragments` shows only `.gitkeep`; a scratch
  project with agents-base and release-planning has `.claude/scripts/collect-metrics.sh` and the requirement line in
  its `CLAUDE.md`.

**T-B release-tester** (`AD-REQ-009-T-B`): every acceptance bullet of the set; the abuse cases of A5, D1, B1 and B3
and the cases of A4 and B2; the collector and the comparison command refusing in a shell without jq. On two scratch
projects with synthetic transcripts and the store's templates, tools from context-manager's dev shell; deletes the
projects afterwards.

## Group C: context-manager collects through its own script
Demo: `ctxm/metrics/tasks.csv` and `ctxm/metrics/v0.8.md` committed through `scripts/metrics.sh`; each run since D3 is
one line; re-running adds nothing.

**C1 standard-worker: jq in the dev shell** (`AD-REQ-009-C1-flake-jq`)
- What, why: O3; jq is needed by the collector in P and by the library's check and tests (M9).
- after: O3 (answered); no 0.8 item touching `flake.nix`, `flake.lock` or `web/package-lock.json` in flight (none
  today). Starts the dated chain (M10).
- scope: `flake.nix`, `flake.lock`, `wiki/pages/architecture/toolchain/README.md` (dev-shell table; shared).
- **boundary: yes.** Inputs nixpkgs; authority the lock and the owner's approval. Abuse:
  `scripts/check-default-shell.sh` still passes with the closure growing only by jq; `nix build .#ctxm` and
  `THIRD-PARTY-NOTICES` unchanged.
- done when: `scripts/check.sh` passes; `jq --version` works inside the dev shell, the version in the submission.
- read: `wiki/pages/architecture/toolchain/README.md`; `wiki/pages/architecture/toolchain/default-shell-check.md`.

**C2 inspector ∥ reviewer** on C1.

**C3 main: `ctxm update` in context-manager.** After B5 and T-B. Show the owner the update plan first, collector files
marked code-running; run when no agent is running. done when: `ctxm status` shows no `modified` or `conflicted` file;
commit `main: templates updated for metrics (AD-REQ-009)`.

**C4 standard-worker: the project's metrics script** (`AD-REQ-009-C4-metrics-script`)
- What, why: `scripts/metrics.sh` runs the managed collector in the dev shell within a budget (nix rules 5-7); its
  line in `docs/scripts.md`.
- after: C2, C3. scope: `scripts/metrics.sh`, `docs/scripts.md` (shared).
- **boundary: yes.** Reads outside the project. Abuse: from a worktree or subfolder, the same records or a refusal,
  never a second set; writes nothing but `ctxm/metrics/` and its `.cache/` log; an over-budget run stops what it
  started.
- CLI: only the collector's `--dry-run`, passed through.
- done when: shellcheck passes from a plain shell and inside the dev shell; `--dry-run` on today's transcripts reports
  line counts only and adds nothing beyond what D3 wrote.
- read: `wiki/pages/development/scripts.md`; `wiki/pages/development/script-budgets/extending.md`.

**C5 inspector ∥ reviewer** on C4.

**C6 main: first collection through the script.** Run `scripts/metrics.sh`; read `git diff ctxm/metrics/`; commit
`main: metrics collected through scripts/metrics.sh`. D3 has already back-filled 0.8 up to its run; this adds what came
after. Run before about 2026-12-20 if D3 has not run (O5). From then on: after each merge and before 0.8's RC.

**T-C release-tester** (`AD-REQ-009-T-C`): the set's acceptance on context-manager's real data: one line per agent run
of a finished item (e.g. `REQ-012-1A-script-budgets`), tokens equal that run's transcript sums; a second run adds
nothing; a compacted main session keeps its earlier usage and its compactions are counted; a forked Leader session's
copied calls and runs counted once; no text reaches `ctxm/metrics/`; the comparison shows context-manager's 0.8 beside
the `leader` back-fill (D3, D4) and beside a scratch project; the report holds numbers and task names only.

## Group E: the wiki page, after 0.8 is released
Librarian batch `AD-REQ-009-docs`, from the doc map, without a `Must cover`: a new `development/metrics.md` (under 600
words, **new space**, names the collector's tool requirement; `development/` has 9 of 10 items, so it fills it); one
collector line in `development/scripts.md` (about 495 words before 1C's line; keep under 600 or split; D4's script gets
a line only if the librarian finds room); a line in `development/README.md`; a row in `wiki/pages/README.md`. Inputs:
the group's commits and every `Docs:` line. Then main gives the owner the summary.

## Waves (at most 3 workers across both repositories; 0.8 shares the slots)
1. C1 at the first free slot (M10). A6 at the next free slot.
2. A3, after C2 merged.
3. A5.
4. D1.
5. D3 (main; owner's go, M8), by 2026-12-08. B1 starts once D1 has merged.
6. B3 ∥ D4 (no shared files; D4 after D3 and B1).
7. B5, then T-B.
8. C3, then C4.
9. C6, then T-C.
10. E after 0.8.

## Findings the plan rests on
- Two copies of the template text (`ai-directives/ctxm/` and the store's fragments, plus the store-only
  `template.toml`); B5 keeps them in step. Library HEAD `c29281a`; store `907e900`.
- One API call spans several records (226 for 115 message ids in one run): a naive sum roughly doubles tokens.
- Resumed or forked sessions copy history: three Leader session files (started 2026-11-07) share 341 message ids and
  the same 59 subagent runs under the same agent ids; per-file sums would count them up to three times.
- Sessions span setups and weeks: one main session runs 2026-11-06 to 2026-11-21; another starts 08:56 on 2026-11-20,
  about half an hour before templates were first applied (`9956404f`, 09:27); one Leader session runs 2026-10-10 to
  2026-11-06 (O9).
- Some top-level sessions start with title and agent-name records (free text, never copied).
- Transcript expiry: Leader transcripts last changed 2026-11-12 to 2026-11-17 (expire around 2026-12-12 to 12-17);
  0.8's 2026-11-20 or later.
- `api-request` records hold whole request bodies in `params`; never copied.
- Subagent `.meta.json` holds `agentType`, `model`, `finished` (role, model, unfinished runs); a running run has no
  `finished`; Leader runs use worker, reviewer, tester, librarian with `TSK-nnn` ids; `description` is free text.
- No separate transcript folders per worktree: subagents sit under the main checkout's sessions.
- The host has jq (system profile) but no shellcheck; context-manager's dev shell has shellcheck; jq there today only
  inside the advisory build, so C1 comes first.
- ctxm's `template.toml` has no field for tool requirements, only a description; the requirement is stated in text
  (A6, B5) and enforced by the collector's own check (A5).
- The doc map's "room for 7 more" in `development/` is out of date: 9 of 10 today.

## Main's decisions (2026-11-21)
- M1: yes (release-tester writes the `Findings:` line; `release-tester.md` joins A6).
- M2, M3, M4, M5: as the plan reads them (M5's "library dev shell" read as M9).
- M6: yes, in the shipped collector (the owner reuses the Leader workflow across projects).
- M7: `main` with setup `leader`.
- M8: as written: the owner's go before D3.
- M9: yes.
- M10: yes, the dated chain goes first until D3 has run (the 2026-12-12 expiry cannot wait; 0.8 slows by one slot at
  most).
- O7: moot for ordering: both games' migrations are applied (42af9aff, 0d106026); bash and jq in each game's flake
  come to the owner at that game's next `ctxm update`.

## Owner's decisions (2026-11-21)
- O1: "bash + jq".
- O2: "It's ok to skip where to take it from and just make it listed as a requirement that needs to be taken care of".
  No library flake; A1 dropped; the requirement stated in A5, A6 and B5.
- O3: "Yes, add jq" (without coreutils; `dev-shell-coreutils-with-c1` stays a proposal).
- O4: "Records + transcripts" (group D).
- O6: "Yes, record them" (main's sessions, role `main`; rules in A5).
- O8, O9: open.
