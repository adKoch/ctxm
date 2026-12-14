# Game feel, tuning feedback and Godot 4 testing/tooling for an AI-agent pipeline

Note on coverage: ~15 tool calls, mostly search-snippet level plus a few repo/page fetches. Evidence on "feel" workflows is thin and largely SEO/blog material; no primary GDC transcripts were retrieved. Date of research 2026-11-06.

## How do developers separate "feel" work from mechanical work (vertical slices, find-the-fun, tuning data, live tweak panels, debug UIs)?

### Takeaway
Feel is treated as an iterative "tuning, juicing, streamlining" polish activity done by a human playing the build; mechanics can be specified and tested. The practical enabler is exposing feel parameters as data (Godot `@export` vars/resources) with a live tweak panel, so the human tunes without agent code changes. Primary-source evidence (Swink, Jonasson/Purho) was only reached indirectly.

### Cited Findings
- "Juice It Or Lose It" (Jonasson and Purho, GDC Europe 2012) argues that making a game "juicy" is one of the best ways to make it satisfying, demonstrated by adding effects to a simple breakout game — [Game Developer coverage via search result](https://gamedeveloper.com/design/video-indies-resist-the-urge-to-juice-it-or-lose-it-); [roblog summary](https://roblog.co.uk/2024/03/juicy-games/)
- A counterpoint at GDC Independent Games Summit warned that added polish may cost some immersion — [Game Developer](https://gamedeveloper.com/design/video-indies-resist-the-urge-to-juice-it-or-lose-it-)
- An academic survey, "Designing Game Feel: A Survey", describes polishing as taking the shape of tuning, juicing and streamlining, and says tuning the physicality of game objects creates cohesion and predictability — [ITU survey](https://pure.itu.dk/en/publications/designing-game-feel-a-survey/)
- Research tools (e.g. "Squeezer") exist that add juice effects to prototypes automatically, building on Jonasson and Purho's list — [AAAI paper](https://ojs.aaai.org/index.php/AIIDE/article/download/18889/18654/22655)
- Blog advice (low rigor, marketing blog): test movement repeatedly and tune acceleration/deceleration/responsiveness; ask playtesters specific feel questions rather than only bug hunting — [Wayline](https://www.wayline.io/blog/market-game-feel-effectively)
- GDTuner (Godot asset library): live-tunes parameters at runtime through an editor bottom panel, a separate F12 window or a mobile bottom sheet; workflow is `@export_group("tunable")` plus an `AutoTunable` child node; "Bake to Source" rewrites GDScript defaults; listed v1.2.0 for Godot 4.3, MIT per listing (verify at the GitHub repo; the page I saw was a mirror) — [Godot asset library](https://godotengine.org/asset-library/asset/4969)
- A Godot debug menu add-on exists but is a performance overlay (FPS/frametime), not a tuning panel — [godot-debug-menu-demo](https://github.com/godot-extended-libraries/godot-debug-menu-demo)
- Vertical slice is described as the stage validating the pipeline and locking main systems — [Dawnmaker postmortem](https://hn.jakechampion.name/reader/https://adrian.gaudebert.fr/blog/post/3-years-of-intense-learning-The-Dawnmaker-Post-mortem); another postmortem says a polished slice can hide neglected systems — [Wayline](https://www.wayline.io/blog/vertical-slices-kill-indie-games-2024); scope creep is highest at the slice, so cut rather than extend — [claude-code-game-studios skill page](https://skillselion.com/skills/donchitos/claude-code-game-studios/vertical-slice)

### Inferences
- A pipeline where agents implement and the owner plans should make "feel parameters" an explicit data surface (resource files with `@export`) so that feel tasks are "owner tunes live, then bake values", not agent code tasks. (Inference from GDTuner workflow.)
- Feel cannot be accepted by a Gherkin test; it needs a human playtest gate, with tests only guarding invariants (e.g. parameters within ranges, determinism).

### Gaps
- Did not retrieve Steve Swink's *Game Feel* text or the GDC Vault talk itself; nothing verified on his "real-time control, simulated space, polish" model beyond general knowledge (not cited here).
- No solid indie postmortems specifically on feel tuning workflows or playtest cadence per change; sources found were SEO blogs.
- Dedicated ImGui-style Godot plugins (e.g. Dear ImGui bindings, Console/"debug menu" addons) not investigated.

## Release planning in game dev: vertical slice vs feature packs, milestone playtests, avoiding late tuning churn

### Takeaway
Only weak, blog-level evidence found. The common advice is a small playable slice (one complete loop, one encounter) early, with scope discipline; vertical slices can mislead if they hide unbuilt systems.

### Cited Findings
- One tutorial suggests a solo developer build a playable vertical slice in a weekend: one complete loop, one encounter, cut everything else — [seeles.ai](https://www.seeles.ai/resources/blogs/solo-developer-playable-vertical-slice-weekend)
- A failed-indie postmortem says its polished slice hid neglected underlying systems — [Wayline](https://www.wayline.io/blog/vertical-slices-kill-indie-games-2024) (marketing blog; treat cautiously)
- Playtest guidance for indies exists but was not verified in detail — [fixgamingchannel](https://www.fixgamingchannel.com/indie-dev-playtest-guide-part-2/)

### Inferences
- For hands-off agents, a release plan could order work as: mechanics (testable) first, then a feel-tuning milestone gated on an owner playtest, with feel parameters already exposed as data so late tuning is a data change and not a code change.

### Gaps
- No credible source on how indies avoid late tuning churn or on playtest cadence; no GDC vault summary retrieved.

## Godot 4 testing tools: GUT, GdUnit4, replay/golden tests, headless, screenshots, licences, maturity, CI speed

### Takeaway
Both GUT and GdUnit4 are MIT-licensed and track Godot 4.x releases closely (up to 4.7). GdUnit4 offers scene runner with input simulation, JUnit/HTML reports and a GitHub Action; GUT is older with more stars. Godot has no built-in replay/golden-screenshot system; third-party MCP tools (Beckett) provide frame-exact input replay.

### Cited Findings
- GdUnit4: MIT licence; ~1.3k stars; master (v7.0.0) targets Godot 4.7/4.7.1/4.8-dev, v6.2.x supports 4.5-4.7.1, older lines 4.0-4.4; simulates mouse, keyboard, touch and input actions, can await signals/return values, mocks/spies scenes; command-line tool, HTML reports, JUnit XML, GitHub Marketplace action — [GitHub](https://github.com/godot-gdunit-labs/gdUnit4)
- A tracker showed gdUnit4 last push April 2026 (secondary) — [gittrend](https://gittrend.io/repo/godot-gdunit-labs/gdUnit4); creator gave a GodotFest 2025 talk — [media.ccc.de](https://app.media.ccc.de/v/godotfest2025-gdunit4-live-demo-technical-overview/audio)
- GUT: MIT licence; ~2.8k stars, 975 commits; 9.7.1 for Godot 4.7.x, 9.6.1 for 4.6.x, 9.5.0 for 4.5.x (version-per-Godot-release scheme); has a CLI; input simulation not mentioned on the repo page — [GitHub](https://github.com/bitwes/Gut)
- Community comparison: GUT suits pure-GDScript projects, gdUnit4 mixed GDScript/C#; a Reddit user migrated GUT to GdUnit4 for CI integration — [skill guide](https://sharedcontext.ai/skills/external/jame581/godot-testing); [r/godot mirror](https://axebps-redlib.hf.space/r/godot/comments/1bbf4fb/ive_recently_started_migrating_all_my_unit_tests) (secondary)
- CI pattern: the gdUnit4 action caches the Godot binary and runs a headless import before tests — [gdUnit4-action](https://github.com/MikeSchulze/gdUnit4-action/blob/master/action.yml); a hand-rolled workflow does a headless cache refresh with a 1-minute timeout — [godot-playfab workflow](https://GitHub.com/Structed/godot-playfab/actions/runs/7432326915/workflow)
- Caching `.godot/` keyed on hashes of `project.godot` and sources, and skipping `--headless --import` when unchanged, is suggested (secondary sources) — [helpmetest](https://helpmetest.com/blog/godot-ci-cd-testing/); [gd-tools-cli](https://pypi.org/project/gd-tools-cli/0.6.0/)
- Headless mode has input-handling issues affecting some test setups — [gdUnit4Net discussion](https://github.com/godot-gdunit-labs/gdUnit4Net/discussions/350)
- Headless has no renderer, so screenshots are blank; screenshot tests need a windowed (or virtual-display) run — [godot-mcp README](https://github.com/CyberIce2077/godot-mcp)
- Replay/determinism: Godot ships no replay subsystem (author's claim); community pattern is fixed RNG seed + fixed physics tick + recorded InputEvent script; check by replaying twice and comparing state hashes — [Tessl skill listing](https://tessl.io/registry/testland/gameplay-recording-replay) (self-assessed registry)
- Static checks: `godot --headless --check-only -s <script>`, gdtoolkit `gdlint`/`gdformat --check` (`pip3 install "gdtoolkit==4.*"`), `godot --headless --import` first on a cold checkout; use only one of GUT/GdUnit4 — [thepromptshelf](https://thepromptshelf.dev/blog/claude-code-godot-gdscript-guide-2026/) (article reports no measured results)

### Inferences
- Because test frameworks are version-coupled to Godot minor releases, the pipeline should pin the Godot version and the matching framework version in the Nix flake/CI.
- Golden "vectors" analogous to the project's own merge vectors could be replay files plus state-hash expectations, not pixel screenshots (pixel goldens need a renderer and are fragile).

### Gaps
- No benchmarks of headless test speed; no confirmed GUT input-simulation docs (GUT does have `InputSender` in its docs from general knowledge, not verified here); GUT release dates not seen.
- No mature Godot golden-screenshot library found.

## People using Claude Code / Codex / Cursor with Godot: write-ups, MCP servers, CLAUDE.md, what worked, licences

### Takeaway
A cluster of community Godot MCP servers exists (MIT-licensed ones verified), giving agents run/stop, logs, scene tree, screenshots and input. Most guides are untested advice; verified results from real projects were not found.

### Cited Findings
- CyberIce2077/godot-mcp: MIT; tools `run_game`, `stop_game`, `get_logs`, `screenshot_game`, `get_scene_tree`, `press_action`; requires an editor addon, Godot 4 (tested on 4.7.2) and Node 20+; 0 stars, 4 commits (very immature) — [GitHub](https://github.com/CyberIce2077/godot-mcp)
- Erodenn/godot-mcp-runtime: MIT; 96 stars, 272 commits; headless scene/node/script/signal editing and GDScript validation, runtime screenshots (960x540 preview, full PNG saved), batched input simulation, UI discovery, live GDScript execution, function profiling; no addon needed — [GitHub](https://github.com/Erodenn/godot-mcp-runtime)
- Beckett: EditorPlugin MCP server (Godot 4.2+, no external process), v1.17.0 on 2026-11-01; Lite (56 tools) MIT/free; Full (92 tools) $15 one-time. Full adds input simulation, record/replay (frame-exact), assertions on node state/expression/text/screenshot, headless CI runner exiting non-zero on failure, frozen-time frame stepping, `mutate` to test suite quality. Limits: injected input does not reach raw polling APIs such as `Input.get_joy_axis`; replays need a fresh play session. Promotional single-author post — [Godot forum](https://forum.godotengine.org/t/beckett-zero-sidecar-mcp-server-for-godot-4-2-the-ai-sees-and-optionally-playtests-your-game/141177/1)
- Other listings: Claude-GoDot-MCP variants (Python server + plugin) and the paid "Godot MCP Pro" (172 tools) — licences and maintenance unchecked — [search results via Glama](https://glama.ai/mcp/servers/CyberIce2077/godot-mcp); [PiMPStudios](https://github.com/PiMPStudios/Claude-GoDot-MCP)
- CLAUDE.md/AGENTS.md advice for Godot: state exact Godot version (APIs change), make static typing a hard rule, name test framework and commands, recommend signals over cross-node calls, add Godot-3-syntax corrections (e.g. old `connect("sig", self, "fn")`), keep file under ~200 lines, wire `gdlint` into a PostToolUse hook, expose scene tree via MCP so agents don't guess node paths — [thepromptshelf](https://thepromptshelf.dev/blog/claude-code-godot-gdscript-guide-2026/); [claudecodeguides](https://claudecodeguides.com/claude-code-godot-gdscript-development-2026/); [vegcale (Japanese)](https://vegcale.com/2026/07/12/godot-claude-code-guide/)
- Common agent pitfalls listed: untyped GDScript, deprecated `TileMap` over `TileMapLayer`, signals connected twice (code and editor), autoload god-objects, `get_node("/root/...")` — [thepromptshelf](https://thepromptshelf.dev/blog/claude-code-godot-gdscript-guide-2026/)

### Inferences
- A default stack for this pipeline: pinned Godot + gdtoolkit + GdUnit4 (or GUT) for the worker's minimal tier; an MCP such as godot-mcp-runtime (MIT, headless-capable) for tester e2e with screenshots/input; Beckett Full is the only found tool with frame-exact replay, but it is paid and single-author.
- The guides are mostly SEO/aggregator content without measured outcomes; only licences and tool lists are verified.

### Gaps
- No first-person case study (blog/Reddit) of Claude Code/Codex shipping a Godot game was retrieved; "what worked/didn't" is therefore unverified.
- No published real CLAUDE.md/AGENTS.md from a Godot repo was retrieved.
- Maintenance dates of the MCP repos were not visible; GUT/GdUnit4 release dates not seen.

## Do AI agents playtest or evaluate feel (bots, telemetry, automated juice metrics)?

### Takeaway
Bots and agents are established for coverage, balance sweeps and anomaly detection; evidence that any automated method can judge subjective feel was not found. Human validation remains the consensus.

### Cited Findings
- EA's Sims Mobile work ("Exploring Gameplay With AI Agents", AIIDE 2018) used agents to explore the game space and test, playing in minutes what testers need days for — [AIIDE](https://ojs.aaai.org/index.php/AIIDE/article/view/13034); [arXiv](https://arxiv.org/pdf/1811.06962.pdf)
- Prior work used genetic algorithms to tune board-game rules and balance a card game — [arXiv](https://arxiv.org/pdf/1811.06962.pdf)
- A survey page reports an LLM-agent metric in Slay the Spire (residual HP per boss) correlated r=0.871 with human win rates for Act 1; could not verify against the original paper — [Emergent Mind](https://www.emergentmind.com/topics/llm-agents-as-game-testers)
- Bots trained on telemetry to find dead ends and tune balance are described in a patent — [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11325048)
- Guidance: validate bot-found balance changes with human A/B before shipping (uncited-figures blog) — [Neural Base](https://theneuralbase.com/ai-for-gaming/learn/beginner/playtesting-automation/)
- Beckett Full lets an LLM drive a game with simulated input and record deterministic playtests, but as pass/fail regression, not feel evaluation — [Godot forum](https://forum.godotengine.org/t/beckett-zero-sidecar-mcp-server-for-godot-4-2-the-ai-sees-and-optionally-playtests-your-game/141177/1)
- Claim that computer-use AI is integrated into studio playtesting is unconfirmed — [metavert.io](https://metavert.io/industry/computer-use-for-gaming) (do not rely on it)

### Inferences
- Objective proxies an agent can compute without judging "fun": input-to-response latency in frames, time-to-reach-max-speed, jump height/apex time, screen-shake amplitude, win-rate/clear-time distributions across scripted bots. These can guard feel regressions against owner-approved baselines (cf. Beckett `save_baseline`, state-hash replays) but cannot set the target.

### Gaps
- No source on automated "juice" metrics; none on telemetry loops used by solo/indie Godot developers; Isaksen's automated playtesting (mentioned in a search summary only) not retrieved.
