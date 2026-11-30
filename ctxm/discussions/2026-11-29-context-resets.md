# 2026-11-29: context resets in the template workflow

After v0.8.0 was released. The owner asked for opinions only, no implementation.

## The owner
> I want you to hear my out and voice your opinions. No implementations yet

> Current release with current setup made from templates ran for a long long long time. I am worried that we
> introduced too many context resets into too many tasks.

## Facts main gathered (git log since v0.7.0, 2026-11-19)
- 769 commits; 450 of them by `main` (bookkeeping: progress, rounds, amendments, approvals).
- About 160 distinct task names for 4 request sets (REQ-010..013); many are `-tidy`, `-followups`, `-nits`, `-fixes`.
- 171 proposals saved in `ctxm/proposals/`; the v0.8 plan is 2375 lines.

## The owner
> so this means that we should probably fix the planner and make it try to have better instructions on separating
> items. Do we actually need task separation if we already do phases?

## Facts main gathered
- `ctxm/planner-guide.md` and `.claude/agents/planner.md` only ever split: "Split larger ones along files", split
  along domains, along component boundaries, a dependency change is an item of its own, concurrent items never share
  a crate. No rule says when to keep work together or how small is too small.
- Each template (rust, cli, multi-component, network-security, web-ui) adds its own split axis.
- The v0.8 plan had 5 milestones, then 3 addenda/replans adding items (proposals sorted: 113 files).
- `.claude/agents/planner.md` is ctxm-managed (written by the templates), so a change goes to the template library.

## The owner
> can you propose how you would change a planner template. Do it in readable html

## main's proposal
`ctxm/discussions/2026-11-29-planner-proposal.html` (also a private page: https://claude.ai/artifact/RwCs1qP8oSXvKHZbZGnrJe).
Proposal only; nothing in `ai-directives` or here changed. Fact used: v0.8 planned 47 work items, replans added 15;
Milestone 4 had 16.

## The owner
> that sounds good let's make a new version of planner with these changes

## main
- Drafted the library's request set REQ-010 (AD-REQ-010 here):
  `/home/adam/projects/ai-directives/main/requests/REQ-010-planner-sizing/request.md`. Planner only, as the owner
  said; the fix loop, proposals and main's bookkeeping are out of scope (a request of their own if wanted). The
  numbers (6 per group, 8 in the dry run) are taken from the proposal, which the owner accepted.
- Librarian map batch `AD-REQ-010-map` started while the owner reviews.

## The owner
> Approve

REQ-010 (library) approved as drafted, after reading `ctxm/discussions/2026-11-29-REQ-010-planner-sizing.html`.
The doc map's questions 1-3 were not answered; they block nothing.

## The owner (Q-O1, first release versions)
> All 0.1.0

Q-M1 (publish only A1's diff, or AD-REQ-009 first) still open.

## The owner (Q-M1, what goes to the store)
> Only REQ-010's change

## The owner (A1 as a fourth worker beside v0.8.1)
> Start now

The 3-worker limit is broken for A1 on the owner's word; A1 touches only planner files in L, which no v0.8.1 item does.

## The owner (A1 nit 2: default for a group crossing domains)
> One item across domains

Recorded in the library's REQ-010 request as the owner's answer; goes to problem-solver in A1's fix round 2.

## The owner (2026-11-30, A4 releases)
> Release both

ctxm@0.1.0 released; nix refused (plan bound to the store HEAD). Asked how to go on with nix and the other 9:
> Release if files match

main's rule from it: dry run right before each release; release only if its file list matches the template's files in
the store (and the earlier dry run where one exists) and nothing is flagged as code-running; else stop and ask.

## The owner (2026-11-30, after A7)
> Apply it

> explain to me how this relatively small update I thought takes so long and requires so much

main's answer in chat: the cost by step (11 agent runs, about 430k agent tokens for a 40-line text change), what was
one-time (store catch-up, first releases, lock format), what the process forced, and main's own choices (fixing nits
through two more rounds).

## The owner (2026-11-30)
> did that even require multi agent work

main's answer in chat: no; one agent doing the edit and one independent read would have been enough. The value the
extra agents added was the inspector's catches (the false `split: parallel`, the domain ambiguity).

## The owner (2026-11-30)
> ok then our setup actually needs sometimes full plan work on requirements and sometimes just simple execution. How
> to handle it in current setup

main's answer in chat: today's nearest path is "out-of-plan work the owner brings goes to problem-solver as a small
request"; main proposes two lanes (full and direct) chosen at approval, as a library request with the fix-loop
changes left out of REQ-010.

## The owner (2026-11-30, the two-lane request)
> Draft it

(interrupted while main read the files)
> do it as if directly, without running everything again

main does it the direct way: the change to `agents-base/CLAUDE.md` in one library branch (`AD-REQ-011-direct-lanes`),
the library check, merge, push; no request set, doc map, planner or review agents. The record is this discussion.
Publishing to the store and releasing are shown to the owner first.

## The owner (2026-11-30)
> Publish and update

AD-REQ-011 goes to the store, agents-base and the templates that link it are released again, and this project's
update is shown before it is applied.

## The owner (2026-11-30)
> Apply it

The shown plan (1b522931) was refused: the store moved meanwhile (05eb0bd, an unreleased agents-base change by someone
else). A new dry run gave the same plan lines and the same incoming diff byte for byte, so main applied it
(2cba1fbc). Only CLAUDE.md changed.
