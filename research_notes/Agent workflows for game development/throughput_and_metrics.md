# Throughput, task sizing, orchestration overhead and metrics for multi-agent coding workflows

Marking: [V] = vendor/self-interested source, [I] = independent/academic, [P] = practitioner opinion. Search was capped (~15 calls); several questions are only partly covered (see Gaps).

## 1. Speed-ups from parallel AI agents; where orchestration overhead dominates

### Takeaway
Independent evidence for net speed-ups is weak and mixed: the one RCT (early 2025) found a 19% slowdown, and vendor/practitioner sources converge on the human review/coordination bottleneck, a practical ceiling of about 3-5 concurrent agents, and multi-agent being poorly suited to tightly-coupled coding work. Multi-agent costs about 15x the tokens of chat.

### Cited Findings
- [I] METR RCT (July 2025): 16 experienced open-source developers, 246 tasks, AI allowed vs. disallowed by random assignment; AI increased completion time by 19%, although developers forecast a 24% speedup and still believed ~20% afterwards. Screen recordings showed less time coding/searching and more prompting, reviewing, waiting, idle. Caveats: small sample, early-2025 tools (mostly Cursor + Claude 3.5/3.7), one heavy Cursor user was faster — [secondary summary of METR](https://tagteam.harvard.edu/hub_feeds/3997/feed_items/14760086/about); [arXiv 2507.09089](https://web3.arxiv.org/pdf/2507.09089)
- [V] Anthropic multi-agent research system: agents use ~4x tokens of chat, multi-agent ~15x; token usage alone explains 80% of performance variance on BrowseComp; multi-agent (Opus 4 lead + Sonnet 4 subagents) beat single-agent Opus 4 by 90.2% on an internal research eval; parallelisation cut research time up to 90% — [Anthropic](https://www.anthropic.com/engineering/multi-agent-research-system)
- [V] Same post, on where it does NOT fit: coding has fewer truly parallelisable subtasks than research; domains needing shared context or with many inter-agent dependencies; low-value tasks (cost must be justified); LLM agents "not yet strong at real-time coordination and delegation" — [Anthropic](https://www.anthropic.com/engineering/multi-agent-research-system)
- [V] Same post, overhead failures: early agents spawned 50 subagents for simple queries, sent each other excessive updates, vague delegation caused duplicated work; synchronous lead-to-subagent execution makes the lead a bottleneck and one slow subagent blocks everything; effort-scaling rules embedded in prompts (1 agent / 3-10 tool calls for simple tasks; 2-4 subagents for comparisons; 10+ only for complex); lead runs 3-5 subagents in parallel — [Anthropic](https://www.anthropic.com/engineering/multi-agent-research-system)
- [V/P] Cognition "Don't Build Multi-Agents" (12 Jun 2025): share full traces, not messages; every action embeds decisions and parallel subagents make conflicting ones; recommends single-threaded linear agent by default, a compression model for very long tasks, subagents only for narrow questions that don't write code — [Cognition](https://cognition.com/blog/dont-build-multi-agents)
- [V] Anthropic "Building effective agents": find the simplest solution, add complexity "only when it demonstrably improves outcomes"; agentic systems trade latency/cost for performance; orchestrator-workers fits when subtasks can't be predicted (e.g. multi-file changes); coding suits agents because tests verify results, but human review still needed; autonomy brings compounding-error risk; route easy work to cheaper models — [Anthropic](https://www.anthropic.com/engineering/building-effective-agents)
- [I] MAST taxonomy (Cemri et al., NeurIPS 2025): 7 MAS frameworks, 200+ tasks, 14 failure modes in 3 categories (specification issues, inter-agent misalignment, task verification); authors argue many failures are system-design issues not just model capability — [arXiv 2503.13657](https://arxiv.org/html/2503.13657v2)
- [P] Simon Willison (Oct 2025): with parallel agents "the natural bottleneck" is how fast he can review results; code from his own specification is far cheaper to review — [simonwillison.net](https://simonwillison.net/2025/Oct/5/parallel-coding-agents/)
- [P] Practitioner blogs put the ceiling at ~3-5 agents (coordination + review burden), with 3 as a comfortable maximum and review load growing roughly linearly with agent count — [Open WebUI docs](https://docs.openwebui.com/ecosystem/computer/use-cases/parallel-agents-on-worktrees.txt); [Superset](https://superset.sh/blog/parallel-coding-agents-guide); [Context Studios (vendor blog, low rigor)](https://www.contextstudios.ai/blog/run-10-claude-code-agents-review-is-your-real-bottleneck.md)
- [I] AIDev dataset studies (agentic PRs on GitHub): agents are faster but their PRs are accepted less often; one analysis of 31,268 closed agentic PRs: 76.8% merged vs 82.8% human; narrowly scoped, well-defined tasks have higher/more stable merge rates; more review activity associated with *lower* merge likelihood for agentic PRs (opposite of human PRs) — [arXiv 2601.18749](https://arxiv.org/html/2601.18749v1); [AIDev](https://arxiv.org/html/2602.09185v1)

### Inferences
- The owner's setup (every report relayed through one orchestrator, 5+ roles per task) pays the 15x-style token and latency overhead on coding work, which the vendors themselves say parallelises poorly. Where tasks are file-disjoint (scopes never overlap, as in the CLAUDE.md rules) 2-3 workers is within the reported 3-5 ceiling, but the human/orchestrator review step is the likely throughput limiter.
- Subagents that return condensed results (1-2k tokens) rather than full reports relayed verbatim would cut orchestrator context load (see section 2).
- METR's result predates 2026 models; do not extrapolate it to the current setup, but it is the only RCT and shows perceived speed-up can diverge from measured speed. Hence measure, don't trust feel.

### Gaps
- No METR 2026 follow-up found; no independent RCT of multi-agent/parallel Claude Code or Codex setups; no quantified team reports of 10+ parallel agents with wall-clock data. No Ronacher/Yegge/Hashimoto sources retrieved (not searched beyond one query).

## 2. Task sizing and context size; effects of long instructions/context

### Takeaway
Performance degrades measurably as context grows and as instruction count grows, even on simple tasks; guidance is to keep the smallest set of high-signal tokens, use just-in-time retrieval, notes and compaction. Agent success falls with task length, and narrowly scoped tasks merge more often.

### Cited Findings
- [V] Anthropic context engineering: context is a finite resource with diminishing returns; "context rot" (recall falls as window fills) appears across models; attention budget, goal is smallest set of high-signal tokens; compaction, structured note-taking (NOTES.md), just-in-time retrieval via file paths/glob/grep; Claude Code loads CLAUDE.md upfront and retrieves the rest on demand; sub-agents explore with tens of thousands of tokens but return ~1,000-2,000 token summaries — [Anthropic](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents)
- [V, independent-style research from a vector-DB company] Chroma Context Rot (July 2025), 18 models: performance declines with input length even on simple tasks; lower question-needle similarity degrades faster; distractors hurt more as length grows; LongMemEval: ~300-token focused prompt vs ~113k-token full prompt gave much higher scores (Claude showed largest gap, mainly via abstention); Claude models hallucinated least — [Chroma](https://www.trychroma.com/research/context-rot)
- [I] IFScale (arXiv 2507.11538, July 2025): 500 keyword-inclusion instructions, 20 models from 7 providers; best frontier model only ~68% at 500 instructions; three degradation patterns; bias toward earlier instructions; reasoning models better but higher variance at extreme density — [arXiv](https://arxiv.org/html/2507.11538v1)
- [I] METR time horizons (arXiv 2503.14499): 50%-success task length doubles roughly every 7 months; Claude 3.7 Sonnet ~50 min at 50% success; 80%-reliability horizon is much shorter (about a third under a constant-hazard model, assumption disputed). Later-model figures (e.g. 12-14+ hours for Opus 4.6) are from secondary blogs and unverified — [arXiv](https://ar5iv.labs.arxiv.org/html/2503.14499); [Forethought on half-life](https://www.forethought.org/research/is-there-a-half-life-for-the-success-rates-of-ai-agents)
- [I] AIDev: narrowly scoped, semantically well-defined agentic PRs have higher, more stable merge rates; agentic PRs have smaller footprints (median 1 commit vs 2) — [arXiv 2601.18749](https://arxiv.org/html/2601.18749v1)

### Inferences
- A 1,200-1,600-word task item plus mandatory wiki pages, CLAUDE.md and rules sits in the regime where IFScale and Chroma show degraded adherence; the instruction count (acceptance criteria, constraints, process rules) probably matters more than raw words. No source gives a recommended word count for task items; the evidence supports "shorter, fewer instructions, retrieve on demand", not a specific number.
- Task sizes should be set against the agent's reliable horizon (80% horizon is the relevant one for unattended work), which is well under the 50% figure.

### Gaps
- No published recommended task size (minutes/LOC/files) for coding agents; no study of task-item length vs worker success; METR's latest horizon values not verified at primary source.

## 3. Stopping process work generating process work (WIP limits, flow, Theory of Constraints)

### Takeaway
I found no agent-specific evidence on limiting self-generated cleanup/correction tasks; only the general logic from the bottleneck findings above applies. This is mostly a gap.

### Cited Findings
- [P] Review bandwidth is the stated binding constraint for parallel agents, so concurrency should be capped by review capacity (i.e. a WIP limit at the constraint) — [Willison](https://simonwillison.net/2025/Oct/5/parallel-coding-agents/); [Open WebUI](https://docs.openwebui.com/ecosystem/computer/use-cases/parallel-agents-on-worktrees.txt)
- [V] Anthropic embeds effort-scaling rules in orchestrator prompts to prevent over-spawning (50 subagents for simple queries) — [Anthropic](https://www.anthropic.com/engineering/multi-agent-research-system)

### Inferences
- Classic Kanban/ToC (identify constraint, subordinate other steps, WIP limits) maps to: constraint = owner/orchestrator planning+review; cap corrections as a share of the release, and require a defect/owner-facing value link for a correction task. These are my inferences from general lean theory, not sourced here.

### Gaps
- No sources found on Kanban/ToC applied to agent pipelines, correction-task ratios, or caps on self-generated tasks. Not searched in depth.

## 4. Measuring whether review, planning and knowledge base pay off

### Takeaway
DORA gives the standard outcome metrics (throughput vs instability) and shows AI raises both; no published standard exists for agent-pipeline metrics, so a "switch a step off" A/B must be designed locally.

### Cited Findings
- [I-ish, industry research programme] DORA 2025 (~5,000 respondents, 100+ hours qualitative): AI adoption now associated with higher throughput (reversing 2024's ~1.5% decrease) but also with increased instability; throughput = lead time, deployment frequency, failed-deployment recovery time; instability = change fail rate and rework rate — [DORA year in review](https://dora.dev/insights/dora-2025-year-in-review/); [DX newsletter summary](https://newsletter.getdx.com/p/doras-2025-research-on-the-impact); secondary summaries, check primary for numbers
- [V] Anthropic: tool-description rewriting measured by a test agent cut task completion time 40% (example of measuring a single process change) — [Anthropic](https://www.anthropic.com/engineering/multi-agent-research-system)
- [V] Kodus (22,743 AI PRs): 48% of AI-review suggestions get fixed (up from 25%); switching reviewer model barely moved outcomes; team/process drove acceptance — [Kodus](https://kodus.io/data/)

### Inferences
- Candidate local metrics (my suggestions): lead time per feature (spec-approved to merged), correction-task share, review-finding acceptance rate (blocking findings that led to a change / total), defect escape rate (defects found after merge, by who found them), tokens and wall-clock per merged task, rounds per task, milestone-test yield (defects/test-hour; the owner's observation that it is rarely finding defects is itself a signal). Run A/B by dropping one step (e.g. per-task wiki references, milestone tester) for one release or alternating tasks and compare lead time and escaped defects. Small N: expect noisy results.

### Gaps
- No published metrics for agent knowledge-base retrieval hit rate, cost per merged task, or "switch a step off" experiments for agent pipelines found. SPACE framework and change-failure-rate for AI-generated changes specifically not retrieved. Rework-rate definition from DORA not verified at primary source.

## 5. Do AI reviewers catch defects? Do tester agents add value over reviewer + tests?

### Takeaway
Evidence is mostly vendor benchmarks with inconsistent definitions; independent data suggests substantial false positives. No evidence found on separate tester agents versus reviewer + automated tests.

### Cited Findings
- [V] Greptile benchmark: 5 tools, 50 real bugs, 5 repos; "caught" requires line-level comment with impact — vendor-run — [Greptile](https://greptile.com/benchmarks)
- [I-ish] Signal65 (Mar 2026) evaluation on real historical bugs across six OSS repos measured precision, which varied widely by tool (exact numbers not extracted) — [Signal65 PDF](https://signal65.com/wp-content/uploads/2026/03/Signal65-Insights_Evaluating-AI-Code-Review-Tools.pdf)
- [secondhand, unverified] A 433-alarm dataset from 178 repos reportedly showed 76% false positives, with model precision only a few points above the 24.2% base rate — [youngju.dev summary](https://www.youngju.dev/blog/2026-07-17-ai-code-review-measured-evidence.en); verify original before citing
- [V] Kodus: 48% of suggestions fixed (see section 4) — [Kodus](https://kodus.io/data/)
- [I] AIDev: more review activity is associated with lower merge likelihood for agentic PRs — [arXiv 2601.18749](https://arxiv.org/html/2601.18749v1)
- [V] Anthropic: coding agents benefit from automated test feedback; human review remains necessary — [Anthropic](https://www.anthropic.com/engineering/building-effective-agents)

### Inferences
- The owner's finding that milestone tests rarely find defects suggests tests the worker and reviewer already run (minimal tier incl. golden vectors) catch most; tester value would then be in e2e or cross-task integration. Testable via the A/B above (track defects found by tester vs escaped).

### Gaps
- No peer-reviewed study of AI-review precision/recall located; no source on separate tester agents versus reviewer plus tests; blog figures not verified.
