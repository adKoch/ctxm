# Published, reusable agent files for Claude Code / Codex CLI (research date 2026-11-06)

Method note: star counts, licences and contents come from GitHub repo pages fetched through a summarising fetch tool. LICENSE files were not opened individually; "MIT" is what the repo page states. The pages did NOT show last-commit dates, so "last update" is a gap for nearly every repo (only version/date hints noted). Nothing was downloaded or executed.

## 1. Which general collections (subagents, skills, CLAUDE.md templates) are widely used, and under what licences?

### Takeaway
The big collections are all MIT (or Apache-2.0 for Anthropic's skills) and are mostly broad catalogues of specialist agents, not Leader/worker/reviewer/tester teams. Adoption is very high (tens to hundreds of thousands of stars). AGENTS.md is an MIT-licensed open format with a small, README-like scope.

### Cited Findings
- anthropics/skills: ~188.1k stars, 22.2k forks. Most skills Apache-2.0; the docx/pdf/pptx/xlsx skills are source-available, NOT open source; licence differs per skill folder. Has `spec/` (Agent Skills spec), `template/`, plugin marketplace config. SKILL.md needs only `name` and `description` frontmatter. 61 commits; no date shown. — [anthropics/skills](https://github.com/anthropics/skills)
- wshobson/agents: 42.3k stars, 4.5k forks, MIT (external plugins have own licences). 94 plugins, 202 agents, 185 skills, 105 commands. Written once in Claude Code plugin format; adapters generate Codex CLI, Cursor, OpenCode, Antigravity CLI, Copilot, Pi. No orchestration engine and no task-sizing guidance on the page. Has a `plugin-eval` static checker. Includes the `godot-gdscript-patterns` skill (see Q2). — [wshobson/agents](https://github.com/wshobson/agents)
- VoltAgent/awesome-claude-code-subagents: 26.4k stars, 3.0k forks, MIT, "161+" agents (About text says 100+) in 10 categories incl. "Meta & Orchestration" and "Quality & Security". Agent = Markdown + YAML frontmatter (`name`, `description`, `tools`, `model`). 535 commits; no date shown. — [VoltAgent/awesome-claude-code-subagents](https://github.com/VoltAgent/awesome-claude-code-subagents)
- hesreallyhim/awesome-claude-code: 57.4k stars, 4.9k forks, 2,331 commits. Licence file exists but type not stated on the captured page (licence not confirmed). Curated index (resources CSV), not a set of agent files itself. — [hesreallyhim/awesome-claude-code](https://github.com/hesreallyhim/awesome-claude-code)
- agentsmd/agents.md: 25.4k stars, 1.9k forks, MIT. "A simple, open format for guiding coding agents", sample sections: dev environment tips, testing instructions, PR instructions. No adoption numbers or named stewards on the page (a Technical_Charter.pdf exists, contents not read). — [agentsmd/agents.md](https://github.com/agentsmd/agents.md)
- Codex custom subagents: one TOML per agent in `.codex/agents/` (project) or `~/.codex/agents/`. Required: `name`, `description`, `developer_instructions`. Optional: `model`, `model_reasoning_effort`, etc. `sandbox_mode`, `approval_policy`, `mcp_servers` are inherited and cannot be set per agent. `[agents] max_concurrent_threads_per_session` caps parallel threads. Page gives no max nesting depth and nothing on worktrees. Official docs example is a read-only "reviewer" agent. — [Codex subagents docs](https://learn.chatgpt.com/docs/agent-configuration/subagents) (redirected from developers.openai.com/codex/subagents)
- Other collections seen only in search listings (not opened): supatest-ai/awesome-claude-code-sub-agents, 0xfurai/claude-code-subagents, rahulvrane/awesome-claude-agents. — [search listing](https://awesome.ecosyste.ms/projects/github.com%2Fsupatest-ai%2Fawesome-claude-code-sub-agents)

### Inferences
- Fit with a Leader/worker/reviewer/tester/librarian setup: these catalogues are mostly a source of prompt wording to borrow (reviewer, test, docs agents), not a team structure. The only mechanic worth copying is wshobson's write-once + generate-per-harness idea if the owner wants both `.claude/agents/*.md` and `.codex/agents/*.toml` kept in sync.
- Codex's inability to set sandbox/approval per agent means a read-only reviewer must be enforced by instructions or the parent session's mode, unlike Claude's per-agent `tools` list.

### Gaps
- Last-commit dates for all repos (not shown by the fetch tool). Check `/commits/main` on each.
- awesome-claude-code licence type and its notable entries.
- Anthropic's own docs on subagents/hooks were not fetched; Anthropic's own subagent examples beyond the skills repo not reviewed.

## 2. Godot-specific agent files, CLAUDE.md/AGENTS.md, skills, MCP servers

### Takeaway
There is a real Godot ecosystem: GodotPrompter (MIT, ~930 stars, 59 skills + 9 agents, actively versioned, Godot 4.3+) is the most credible dedicated one; Claude-Code-Game-Studios has a Godot specialist set inside a much heavier studio framework; several MIT Godot MCP servers exist, led by Coding-Solo/godot-mcp (6.5k stars).

### Cited Findings
- jame581/GodotPrompter: 930 stars, 63 forks, 587 commits, MIT. "Agentic skills framework for Godot 4.x"; README names v1.16.0 latest. 9 agents (godot-game-architect, godot-game-dev, godot-code-reviewer, godot-shader-author, godot-performance-profiler, godot-animator, godot-csharp-engineer, godot-ui-designer, godot-tools-engineer). 59 skills (8 core/process, gameplay systems 13, build & deploy 6, scripting 4, addons: LimboAI, Beehave, Popochiu, Dialogue Manager, Phantom Camera). Targets Godot 4.3+, examples checked against 4.7.2. Has `evals/`, `hooks/`, `tests/`, and root AGENTS.md, CLAUDE.md, GEMINI.md plus .claude-plugin/.codex/.cursor-plugin/.opencode folders. Last commit date not shown. — [GodotPrompter](https://github.com/jame581/GodotPrompter)
- wshobson `godot-gdscript-patterns` skill (signals, scenes, state machines, optimisation); follows the SKILL.md standard; aggregators advise reviewing it before use. Licence inherits repo MIT. — [claude-plugins.dev listing](https://claude-plugins.dev/skills/@wshobson/agents/godot-gdscript-patterns)
- Donchitos/Claude-Code-Game-Studios: 36.0k stars, 4.8k forks, MIT. README: 49 agents, 74 skills (About blurb says 72, internally inconsistent), 12 hooks, 11 rules. Godot 4 has a dedicated agent set (`godot-specialist`); Unity and UE5 too. Hierarchy of directors, leads, specialists; 7-phase pipeline in `workflow-catalog.yaml`; protocol "Ask, present options, you decide, draft, approve". README itself warns a `standard` rigor run wrote 30 documents before first game code and "bought traceability, not a better game"; default is `minimal`. A v1.0.0 release dated 2026-05-13 is reported by a third-party blog. — [repo](https://github.com/Donchitos/Claude-Code-Game-Studios), [DevelopersDigest analysis](https://www.developersdigest.tech/blog/claude-code-game-studios-49-agents-rigor-analysis-2026)
- Star counts for that repo disagree across sources (6.6k in one article vs 30k+ vs 36.0k on the repo page); use the repo page figure. — [search results](https://github.com/Donchitos/Claude-Code-Game-Studios/releases/tag/v0.1.0)
- Coding-Solo/godot-mcp: 6.5k stars, 525 forks, MIT, 60 commits, 40 open issues, 35 open PRs (the PR backlog suggests maintainer slowness; inference). Tools: launch_editor, run_project, get_debug_output, stop_project, get_godot_version, list_projects, get_project_info, create_scene, add_node, load_sprite, export_mesh_library, save_scene, get_uid, update_project_uids. — [Coding-Solo/godot-mcp](https://github.com/Coding-Solo/godot-mcp)
- Other Godot MCP servers (from third-party listings, repos NOT opened): youssof20/godot-mcp (editor addon + WebSocket), wgt19861219/godot-mcp-enhanced (MIT, claims 130+ tools, Godot 4.3, also on Godot Asset Library), tomyud1/godot-mcp (npm `godot-mcp-server`), bradypp/godot-mcp, satelliteoflove/godot-mcp, commercial GDAI MCP. — [Summer Engine guide](https://www.summerengine.com/de/blog/godot-mcp-servers-guide), [Asset Library entry](https://godotengine.org/asset-library/asset/edit/22817)
- A 2026 blog suggests CLAUDE.md Godot rules such as "physics movement in _physics_process(), visual interpolation in _process()". Low-authority source. — [claude-skills-guide](https://claude-skills-guide-3lc.pages.dev/claude-code-godot-gdscript-development-2026/)

### Inferences
- GodotPrompter is the best raw material for a Godot librarian/wiki seed and for worker/reviewer skills: its skills are reference knowledge (loadable on demand), its agent roles overlap with worker/reviewer but are specialist-by-domain rather than by process role. It is small enough to cherry-pick from; its own CLAUDE.md/AGENTS.md can be read as a working example.
- Claude-Code-Game-Studios is more useful as a cautionary example (its own README concedes heavy process underperforms) than as a template.
- Godot MCP servers matter mainly for a tester role (run project, capture debug output); none verified for headless/CI use.

### Gaps
- Last commit dates and open-issue health for GodotPrompter and all MCP servers.
- Godot Asset Library / forum / Hacker News practitioner write-ups were not searched in depth.
- No dedicated, widely adopted Godot CLAUDE.md template repo was found; none verified.
- GDScript test frameworks (GUT, gdUnit4) and headless run guidance as agent skills not searched.

## 3. Spec-driven / plan-then-execute kits and their role and task formats

### Takeaway
Spec Kit, BMAD, Taskmaster, superpowers and Ruflo (formerly claude-flow) are all large and popular; only superpowers explicitly maps to a per-task subagent + two-stage review + worktree loop like the Leader setup. Task formats were mostly not visible on the pages fetched.

### Cited Findings
- obra/superpowers: 313.5k stars, 27.9k forks, MIT, 687 commits. Skills: brainstorming, writing-plans, executing-plans, dispatching-parallel-agents, requesting/receiving-code-review, using-git-worktrees, finishing-a-development-branch, subagent-driven-development, test-driven-development, systematic-debugging, verification-before-completion, writing-skills. — [obra/superpowers](https://github.com/obra/superpowers)
- github/spec-kit: 148.1k stars, 13.3k forks, MIT, 2,377 commits. Commands `/speckit-constitution`, `-specify`, `-plan`, `-tasks`, `-implement`, `-converge` (loop until "Converged"); extensions for bug-fixing and idea assessment. Task output format not described on the page. — [github/spec-kit](https://github.com/github/spec-kit)
- bmad-code-org/BMAD-METHOD: 55.1k stars, 6.1k forks, MIT (name is a trademark of BMad Code, LLC). v6.12 stable, now bug-fix only; v7 in alpha, ETA "mid-November 2026". Includes BMad Game Dev Studio (Unity, Unreal, Godot, Phaser) and a Test Architect add-on. "Right-sized process": small changes go straight to build; a "Choose a Planning Path" guide. Role and story formats not on the fetched page. — [BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD)
- eyaltoledano/claude-task-master (Taskmaster): 28.3k stars, 2.6k forks, 1,216 commits. Licence is "MIT with Commons Clause": cannot sell the tool, host it as a service or build competing products (relevant for a project planning a hosted server, though this repo is a different product). Tools: expand_task, expand_all, add_subtask, update_subtask, analyze_project_complexity, complexity_report; `.taskmaster` folder. JSON task format not shown. — [claude-task-master](https://github.com/eyaltoledano/claude-task-master)
- ruvnet/claude-flow, now "Ruflo": 81.1k stars, 9.5k forks, MIT, 10,220 commits. Swarm coordination, vector memory, 98-100+ agents, 406 MCP tools, federation. Counts inconsistent within README. Very large surface area. — [ruvnet/claude-flow](https://github.com/ruvnet/claude-flow)

### Inferences
- Superpowers' subagent-driven-development (fresh subagent per task, spec-compliance review then code-quality review) is the closest published match to Leader -> worker -> reviewer. Two ideas that differ from the owner's setup: a two-stage review split (spec compliance separate from quality), and an explicit cheaper mode (`executing-plans`: all tasks inline, one review at the end).
- Spec Kit's `converge` (iterate implement until spec and code agree) and constitution file are comparable to Gherkin criteria + rules; BMAD's "choose a planning path" is a size-based process switch the Leader setup lacks (a trivial-change fast path).
- Ruflo/claude-flow is the opposite of a minimal setup; poor fit.

### Gaps
- Actual task/story file templates (Spec Kit tasks.md, BMAD stories, Taskmaster tasks.json) were not read; need the docs or template folders.
- Kiro-style specs (requirements.md/design.md/tasks.md, EARS notation) not researched.
- Last release dates unknown for all.

## 4. Per-task overhead, task sizing, parallel agents with worktrees, avoiding bloat

### Takeaway
Explicit treatment of these is rare. Superpowers sizes tasks at 2-5 minutes and uses worktrees; Claude-Code-Game-Studios documents that heavy process measurably hurt and defaults to `minimal`; BMAD scales planning to change size. wshobson/VoltAgent say nothing on sizing.

### Cited Findings
- Superpowers: writing-plans splits work into tasks of about 2-5 minutes, each with exact file paths, complete code and verification steps; using-git-worktrees creates an isolated branch workspace and verifies a clean test baseline after design approval; executing-plans is the lower-cost alternative; "Complexity reduction" is a stated philosophy but bloat is not discussed directly. — [obra/superpowers](https://github.com/obra/superpowers)
- Claude-Code-Game-Studios: rigor levels with `minimal` as default because `standard` produced 30 documents before code; mentions `story_granularity`, an `/estimate` skill and a `.worktreeinclude` file, none explained on the page. — [repo](https://github.com/Donchitos/Claude-Code-Game-Studios)
- BMAD: planning depth scales with change size. — [BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD)
- Codex: `max_concurrent_threads_per_session` caps parallel subagents; worktree behaviour not covered on the subagents page. — [Codex docs](https://learn.chatgpt.com/docs/agent-configuration/subagents)
- Spec Kit, wshobson/agents and VoltAgent pages: no task-sizing or bloat guidance found. — [spec-kit](https://github.com/github/spec-kit), [wshobson](https://github.com/wshobson/agents)

### Inferences
- The owner's ~30 min task target is much coarser than superpowers' 2-5 minutes; the per-task overhead (review, record, merge) is the reason the owner's setup should NOT go that small. Superpowers' lighter inline mode and Game Studios' rigor dial are the two published precedents for a "skip ceremony for small changes" switch.
- No source quantified overhead (time/tokens per task); the one hard data point is the Game Studios README admission about 30 documents.

### Gaps
- No benchmarks or practitioner measurements of multi-agent overhead found; HN and blog write-ups were not searched.
- Worktree-parallel patterns beyond superpowers (e.g. Claude Code's own `isolation: worktree` docs) not fetched.
