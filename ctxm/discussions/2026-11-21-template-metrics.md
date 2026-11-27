# 2026-11-21: metrics for comparing template setups

## The owner
"It's kind of hard to track with current templates metrics that we could use later to compare different template
setups. Propose setup where we would gather and save them"

## main's proposal (draft, not approved)

### What a "setup" is
A fingerprint saved with every record: the library commit and the applied templates (from `.ctxm/`), each role's
model and effort (from `.claude/agents/*.md`), and the project. Two runs compare only when their fingerprints differ
in something named.

### What is measured
One record per **task** (one agent run), rolled up per **item**, per **release**.

| Group | Metric | Source |
|---|---|---|
| Cost | input / output / cache tokens, model, effort, wall time per task and role | Claude Code transcripts (`~/.claude/projects/<project>/<session>/subagents/*.jsonl`: task name in the first prompt, usage and timestamps per message) |
| Flow | rounds per item; items at the 3-round limit; exceptions and replans; out-of-plan requests; proposals raised | `ctxm/` records, task names in git commits |
| Review | findings per round by kind (blocking / nit) and by role (inspector / reviewer) | one fixed line at the end of each report: `Findings: <blocking> blocking, <nits> nits` |
| Escapes | defects found at milestone and final tests (got past review); RCs needed until accepted; owner change requests at RC; `regression on main` events; check failures after a merge | release-tester reports, RC records, `ctxm/main/progress.md` |
| Owner effort | questions brought to the owner; time items waited on the owner | `ctxm/discussions/`, progress |
| Product | `scripts/check.sh` time on main; lines changed; tests added | git, check output |

Numbers are derived from transcripts and git wherever possible; agents self-report only the findings line. No
prompt or file text is saved, only numbers and task names.

### Where they are saved
- `ctxm/metrics/tasks.csv`: one line per task (task, item, role, model, effort, start, end, tokens, rounds, findings),
  append-only, committed.
- `ctxm/metrics/<release>.md`: the release roll-up with the setup fingerprint; the RC record's "numbers the project
  tracks" section is taken from it.
- A collector script reads the transcripts, git and `ctxm/`, and writes only these files. main runs it after each
  merge and before each RC.
- Comparison: a script in the template library reads every project's `ctxm/metrics/` and prints setups side by side
  (cost per item, rounds per item, escaped defects per item, owner questions per item).

### Baseline
Back-fill 0.8 so far from today's transcripts; back-fill 0.1–0.7 partly from `records/` (rounds, defects, RCs),
marked as the pre-template "Leader" setup. That gives the first comparison: old setup vs templates.

### Does compaction lose the token numbers? (owner, 2026-11-21)
The owner: "ok, but doesnt what is reported in regards to tokens etc lost upon changing context multiple times etc?"

main checked the transcripts. Compaction does not delete anything from the transcript file: it appends a
`compact_boundary` record (with the token count before and after) and carries on in the same file. Session
d04239d1 has 12 compactions and still holds 796 usage records from before the first one. Subagent runs have
transcripts of their own, and an agent resumed later appends to the same file. What can actually be lost:
- **Retention:** Claude Code deletes old transcripts (`cleanupPeriodDays`, default 30 days; this machine does not
  set it). The collector therefore copies the numbers into `ctxm/metrics/` right after each merge, not at release
  time, and the transcripts are never the place the numbers are kept.
- **The compaction call itself:** whether the tokens spent on writing the summary are in the transcript is not
  checked yet; the collector counts the compactions per task (from `compact_boundary`) so they are visible either
  way.
- **Counting:** usage is per API call, and cache reads repeat on every call, so input, cache-read, cache-write and
  output are summed separately, never added together.

### Placement (owner, 2026-11-21)
The owner: "In the templates". Drafted as the library's request set
`ai-directives/main/requests/REQ-009-setup-metrics/request.md`, waiting for approval; timing still open.

### Open for the owner (at the time of the proposal)
1. Placement: a template change in the library (agents-metawork: main's duty, the record format, the findings line;
   the collector and comparison scripts in the library), so every project gathers the same numbers; or this
   project's own layer first, promoted later. main's lean: the template, since comparing setups needs the same
   metrics everywhere.
2. Timing: start in 0.8 (back-fill now), or after 0.8 is released.

### Timing (owner, 2026-11-21)
The owner: "With 0.8, back-fill". Recorded in the library's REQ-009; the request set itself still waits for approval.

### Approval (owner, 2026-11-21)
The owner: "Approve". REQ-009 in the library is approved, with its two open points (back-fill of 0.1-0.7, the
collector's tooling) left for the owner. Task names use the prefix `AD-` (`AD-REQ-009-…`) so they do not collide
with this project's archived REQ-009.

### Doc map (2026-11-21)
Librarian `AD-REQ-009-map`: `ai-directives/main/requests/REQ-009-setup-metrics/doc-map.md`; four questions for the
owner (outline topic, collector tooling, compaction-summary tokens, no library outline yet); proposal saved as
`ctxm/proposals/process-outline-topic.md`.
- Outline topic: "Let's add it for later actually so that it could be added to new version of librarian". Out of
  scope for REQ-009; kept as a proposal for the librarian's next version.

### Plan decisions (owner, 2026-11-21)
- O1, the collector's language: "bash + jq".
- O2, a flake for the library: "It's ok to skip where to take it from and just make it listed as a requirement that
  needs to be taken care of".
- O3, jq in context-manager's dev shell: "Yes, add jq" (coreutils not added with it).
- O4, the Leader baseline: "Records + transcripts".
- O6, main's own sessions: "Yes, record them".
AD-REQ-009 amendment 1 drafted in the library's request set (no back-fill; metrics start at the first collection); waits for the owner's approval.
AD-REQ-009 amendment 1 approved (owner, 2026-11-22): "Approve".

## AD-A5 fix round 1 (2026-11-22): two points for the owner
- Q-O12 (main to the owner, open): a known limit stays in the collector. When a fork or resume copies a session's
  calls under its own id, and the original transcript is deleted (Claude Code's cleanup) before the fork's first
  line, the copied calls are counted a second time. Closing it needs a record of counted message ids in
  `ctxm/metrics/` (a new file, or a column). Accept the limit (documented on the format page), or add the record?
- Q-O13 (main to the owner, information and a question): of 740 real runs in this project's transcripts, 267 (36%)
  never count as finished (118 have no `.meta.json`, 149 lack `finished`), so the collector would never write them;
  and only 91 of 743 runs name their task in the form the collector reads (``Task: `<name>` `` in the first prompt).
  The worker proposed that agents-base `CLAUDE.md` tells main to always name the task that way (proposal
  `dispatch-task-name-form`).
- Q-O12 answered (owner, 2026-11-27, "Accept the limit"): a copy that outlives its original may be counted twice;
  the limit stays documented on the format page; no record of counted call ids in `ctxm/metrics/` (proposal
  `counted-calls-file` closed by this answer).
- Q-O13 answered (owner, 2026-11-27, "Yes, add the rule"): agents-base `CLAUDE.md` tells main to name the task in
  every dispatch as ``Task: `<task name>` ``, the form the collector reads. A change to the template's text: it goes
  to `planner` as an item of the AD-REQ-009 set (with proposal `collector-tool-line`, a fix inside the set), before
  AD-B5 publishes to the store.

## AD-A5 merged (2026-11-27): Q-O12 again, with what the second inspection found
- main to the owner: the collector is merged into the library (3ebf72c). The second inspection found the limit you
  accepted is wider, and that the fix can also lose calls:
  1. A session's own calls can be lost, silently, in a chain of copies: when session B copies A with renamed records
     and B's line is written while A is still open, a call A made inside B's time span is later counted by neither.
     It needs three sessions forking in a row (or a copy that is less than a whole prefix, not yet seen).
  2. The double count also happens when a transcript can't be read whole (one broken line, or a line over 8 MiB), not
     only when it is deleted; and in the other direction, when the fork's own transcript goes first.
  The inspector's root fix is the one you declined: keep which calls were counted, by id, beside `tasks.csv`. Still
  accept the limit (documented wider, with the loss case), or add the record?

## AD-B3 submitted (2026-11-27): Q-O16
- Q-O16 (main to the owner, open, not blocking the review): requirement 6 says the comparison shows setups side by
  side "per item: cost, rounds, escaped defects, owner questions". AD-B3 shows cost and rounds per item, but escaped
  defects and owner questions per plan, because AD-B1's roll-up counts those two only for the whole plan. Its worker:
  "Deviation from requirement 6: escaped defects and owner questions are shown per plan, not per item. B1's roll-up
  only counts them for the whole plan, and `docs/compare-setups.md` says so." Accept per plan for these two, or have
  them counted per item (the roll-up and the comparison change)?
- Q-O17 (main to the owner, open; blocks AD-B3's merge): AD-B4's inspector, finding 4 (blocking): "`comparison.jq`
  (`plans`, `plan_columns`) and `comparison_text.jq` put two setups in one figure table only when their projects hold
  a roll-up with the same plan file name. Items line up only when the task names are the same." "Amendment 1.2 says
  comparisons will be between later releases. Within one project those are different plans (`v0.9` and `v0.10`), so
  each gets its own section with one column." "Two different projects (AD-T-C: "context-manager beside a scratch
  project") share no task names." "In both uses the set names, no figure stands side by side; only the Setups list
  does." Also told (nit 10): "because a roll-up must match byte for byte, a project kept on an older template version
  cannot be compared with a newer one from any single library checkout once the roll-up layout has changed. Yet
  comparing template versions is the set's goal." What should stand side by side when plans and task names differ?
