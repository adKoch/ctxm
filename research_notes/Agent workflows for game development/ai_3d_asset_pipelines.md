# AI agents generating 3D models and animation for games via Blender (bpy scripts / Blender MCP), and fast generate-render-critique loops

Research date 2026-11-06. About 15 tool calls. WebSearch returns summaries, not raw pages, so items marked "search summary" were not checked against the primary page. Nothing was downloaded or executed.

## 1. Which tools exist (Blender MCP, LLM-to-Blender research, procedural libraries), licences and maturity

### Takeaway
Blender MCP (ahujasid, MIT, about 33.5k stars) is the dominant live-session tool. For headless, script-first work like your repo's make.py, the closest published analogue is the multi-agent LL3M paper. The research systems (BlenderAlchemy, BlenderGym, LL3M, BlenderLLM) are mostly papers and benchmarks, not production tools. Licences vary, and several are non-commercial or unstated.

### Cited Findings
- Blender MCP (ahujasid) is MIT-licensed, about 33.5k stars, 3.0k forks, 266 commits on main, 27 open issues and 23 open PRs. It exposes nine tools: `execute_blender_code`, `look` (viewport, camera, multi-angle or animation-strip views and renders), `get_scene_info`, `generate_3d` (Tripo, Hunyuan3D, Hyper3D Rodin, Meshy), `search_assets`/`import_asset` (Poly Haven, Sketchfab, Poly Pizza), `get_addon_status`, `disable_telemetry`, `record_trajectory_feedback`. — [GitHub ahujasid/blender-mcp](https://github.com/ahujasid/blender-mcp)
- Its security notes: the addon socket has no authentication or encryption. `execute_blender_code` runs arbitrary Python. `BLENDER_MCP_SAFE_MODE=1` exists but is off by default. A minimal anonymous usage record is collected by default, and content telemetry is opt-in. — [GitHub ahujasid/blender-mcp](https://github.com/ahujasid/blender-mcp)
- Rename: the PyPI package moved from `blender-mcp` to `mcp-for-blender`, and `uvx blender-mcp` still works. One aggregator claims the later version is GPL-3.0, which is unverified. The repo page I fetched says MIT. — [GitHub](https://github.com/ahujasid/blender-mcp); aggregator claim at [aiwiki.ai](https://aiwiki.ai/wiki/blender_mcp/raw), conflicting and unverified
- Hackaday (May 2025) described the addon as letting an LLM drive Blender through arbitrary Python, with a low-poly cabin built from a reference image as the demo. — [Hackaday](https://hackaday.com/2025/05/18/mcp-blender-addon-lets-ai-take-the-wheel-and-wield-the-tools)
- Blender Agent Skills (EL4CTEO/blender-skills) is MIT with 28 skills for Claude Code, Codex, Gemini CLI, Copilot, Cursor and OpenCode. It targets Blender 5.2 LTS+ and runs headless by default, with an optional MCP server. Relevant skills: `blender-core`, `blender-asset-qa` (z-fighting, floating parts, bad normals, weights, textures), `blender-rendering` (Cycles, EEVEE, batch), `blender-export-pipelines` (including Godot), `blender-game-optimization` (budgets, LODs, draw calls). It has 67 headless Blender tests, installs through the Claude Code plugin marketplace, and has no separate render-critique loop. — [wiki](https://github.com/EL4CTEO/blender-skills/wiki)
- Other community Blender skills for Claude Code: a "blender" skill in major-ai-skills covering headless `blender --background --python` batch rendering and EEVEE/Cycles setup; a boernmaster CLAUDE.md-style setup for headless Blender on a Linux GPU box driven over MCP on a fixed port. — [search summary: major-ai-skills SKILL.md](https://app.unpkg.com/major-ai-skills@2.3.0/files/skills/blender/SKILL.md); [tomevault](https://tomevault.io/tome/boernmaster/blender_skill)
- A guide on Claude Code for Blender Python suggests CLAUDE.md rules: run headless with no GUI dependency, pin the Blender version, check the API version before calls. — [search summary](https://claude-skills-guide-3lc.pages.dev/claude-code-blender-python-scripting-2026/). Low-quality SEO-style source.
- BlenderAlchemy (Huang, Yang, Guibas, ECCV 2024): a vision-aware edit generator proposes program variants and a state evaluator picks between them. It uses GPT-4V, covers procedural material, geometry and lighting edits, and uses "imagined" reference images from text-to-image. — [arXiv 2404.17672](https://arxiv.org/pdf/2404.17672); [ECCV poster](https://eccv2024.ecva.net/virtual/2024/poster/190)
- BlenderGym (CVPR 2025): 245 start/goal scene pairs over five tasks (object placement, lighting, procedural material, blend shapes, procedural geometry). Scoring uses image and 3D metrics, with no VLM judge. Even the best VLM systems struggle with tasks easy for human Blender users. — [arXiv 2504.01786](https://arxiv.org/abs/2504.01786v1); [CVPR page](https://openaccess.thecvf.com/content/CVPR2025/html/Gu_BlenderGym_Benchmarking_Foundational_Model_Systems_for_Graphics_Editing_CVPR_2025_paper.html)
- LL3M (Lu et al., arXiv 2508.08228, Aug 2025): six agents (planner, retrieval, coding, critic, verification, user feedback), orchestrated with AutoGen, Blender 4.4, and a BlenderRAG store built from Blender API docs. — [arXiv HTML](https://arxiv.org/html/2508.08228v1); [project page](https://threedle.github.io/ll3m)
- BlenderRAG effect in LL3M: average complex operations rose from 1.20 to 5.86, and errors fell from 3.29 to 2.43 (about 26%). — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- BlenderLLM (arXiv 2412.14203, Dec 2024): Qwen2.5-Coder-7B-Instruct fine-tuned on BlendNet (about 8k pairs in the paper, 12k in the README), with self-improvement and CADBench, scored with GPT-4o. It claims to beat GPT-4o, o1-preview, Claude-3.5-Sonnet and Gemini-1.5-Pro (self-reported). No licence is stated in the README I saw. The base model is Apache-2.0. — [arXiv](https://arxiv.org/html/2412.14203); [sourcepulse](https://www.sourcepulse.org/projects/1847383)
- MeshCoder (arXiv 2508.14879): point clouds to editable Blender Python code. The Hugging Face repo says CC-BY-NC-SA 4.0, so it is non-commercial. — [HF InternRobotics/MeshCoder](https://huggingface.co/InternRobotics/MeshCoder)
- SceneCraft (arXiv 2403.01248): LLM agent converting text to Blender scripts. I could not confirm a code release or licence. — [arXiv](https://arxiv.org/abs/2403.01248v1)
- Infinigen (Princeton) is BSD-3-Clause, built on Blender. Infinigen Indoors is also BSD, since Infinigen 1.4.0. Exporting individual assets requires baking the procedural elements. — [CG Channel 2025](https://www.cgchannel.com/2025/06/open-source-tool-infinigen-indoors-generates-procedural-3d-interiors/)

### Inferences
- For a make.py-per-asset repo, you do not need Blender MCP. Its value is a persistent live session. Its `look` tool (multi-angle and animation-strip views) is a design reference for your review-sheet step.
- BlenderRAG's result suggests that a small local cheat-sheet or snippet file of the bpy API (the bpy version your repo pins) cuts errors and wasted builds. This is an inference from one paper's numbers.
- MeshCoder is unusable for commercial work, and BlenderLLM's licence is unclear. Neither is a reason to switch away from a frontier model plus scripts.

### Gaps
- Licences for 3D-GPT, SceneCraft and BlenderLLM code were not confirmed (search returned nothing for 3D-GPT).
- Whether the GPL claim for the renamed blender-mcp is true. The fetched repo page says MIT.
- Original BlenderGPT repo and licence: not researched.
- Infinigen maturity in 2026 (releases, Blender version support) not checked. Geometry Nodes libraries were not researched.

## 2. How these systems structure critique, iteration counts and cost

### Takeaway
Published systems use a VLM critic on multi-view Eevee renders plus a separate verifier that checks the fixes were applied. They report about 6 minutes of auto-refinement per asset. I found no ablation showing how many critique rounds help, and the one paper that tested a critic showed it only qualitatively, so the diminishing-returns question remains open.

### Cited Findings
- LL3M critic: renders the asset from several angles with adaptive camera distance. A VLM outputs critiques, each as a visual problem plus a suggested fix. Five views (m=5) go to the critic and verifier, rendered in Eevee "to save time". — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- LL3M verification agent: re-renders, compares the new and earlier renders and critiques, and checks each proposed fix was applied. — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- LL3M has no fixed iteration count. The loop runs until the verifier approves. User-guided edits followed: about 59% of edit examples needed one instruction, and the rest needed 3 to 4. — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- LL3M timings, averaged over 33 generations: about 4 minutes for initial creation, about 6 minutes for auto-refinement, about 38 seconds per user edit. No monetary cost reported. — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- LL3M models: planner and retrieval GPT-4o, coder Claude 3.7 Sonnet, critic and verifier on Gemini 2.0 Flash for visual analysis. The paper is inconsistent between its Section 4.1 and Appendix A.2. — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- LL3M limits: VLMs miss spatial artifacts, such as a watering can whose handles stay disconnected after auto-refinement. Spatial edits needed several user follow-ups. The agent ablation is qualitative only (Figs 16 and 17). — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- BlenderGym: the verifier guiding inference-time scaling can itself be improved by scaling. Inference compute is not uniformly effective and is best split between generation and verification. — [arXiv 2504.01786](https://arxiv.org/abs/2504.01786v1)
- BlenderAlchemy's motivation is that out-of-the-box VLMs poorly understand the visual consequences of Blender program edits, so it uses search over variants, with a VLM picking the best. — [arXiv 2404.17672](https://arxiv.org/pdf/2404.17672)

### Inferences
- Your 3-round critic cap is consistent with the literature's pattern (loop until a verifier passes, then hand to a human), but no source I found justifies 3 specifically.
- The critic misses spatial and connectivity faults (LL3M). Those faults are checkable numerically (disconnected components, bounding boxes), which supports moving them out of the VLM loop.
- BlenderGym suggests a cheap strong verifier matters more than more generation rounds, though I did not see its numeric results.

### Gaps
- No source quantifying score vs. number of critique rounds. I did not read the BlenderGym tables, so there may be per-step numbers in the full paper.
- No per-iteration token cost or dollar figures for any system.
- Greyscale/silhouette-specific critique: I found no published practice of this kind.

## 3. Practices that cut iteration time, and generative 3D as a starting point

### Takeaway
The evidence found is thin for numeric-first checking, and stronger for Eevee/low-res renders (LL3M) and for generative image-to-3D (TRELLIS.2 about 3 to 60 seconds on an H100). Generated meshes still need triangle targets, pivots, hierarchy, collision and LODs, so they are a starting point for scripted cleanup, not a final asset.

### Cited Findings
- LL3M renders critic views in Eevee to save time. — [LL3M HTML](https://arxiv.org/html/2508.08228v1)
- Blender Agent Skills ships numeric/structural QA as a skill (`blender-asset-qa`: z-fighting, floating parts, bad normals, weights, textures) and budget guidance (`blender-game-optimization`: poly and LOD budgets, draw calls). — [wiki](https://github.com/EL4CTEO/blender-skills/wiki)
- Blender MCP lets one live session persist so no restart or rebuild cost is paid per step, but with no sandbox. — [GitHub](https://github.com/ahujasid/blender-mcp); [Hackaday](https://hackaday.com/2025/05/18/mcp-blender-addon-lets-ai-take-the-wheel-and-wield-the-tools)
- A vendor workflow splits the job: Claude plans and writes Python, Blender builds a grey-box low-poly pass, other tools do textures. A reviewer found "low poly" prompts followed but results roundish and rough. — [Picsart](https://picsart.com/blog/create-with-blender-mcp-and-picsart-mcp-in-claude/) (vendor pitch), [Hackaday](https://hackaday.com/2025/05/18/mcp-blender-addon-lets-ai-take-the-wheel-and-wield-the-tools)
- TRELLIS.2-4B (Microsoft): MIT for code and model (some dependencies such as nvdiffrast and nvdiffrec have their own licences). On an H100: about 3 s at 512³, about 17 s at 1024³, about 60 s at 1536³. Outputs PBR GLB, exported OPAQUE by default. Needs an NVIDIA GPU with at least 24 GB, tested on Linux only. — [GitHub microsoft/TRELLIS.2](https://github.com/microsoft/TRELLIS.2)
- Hunyuan3D 2.1: Tencent Hunyuan 3D 2.1 Community License (13 June 2025). Worldwide except the EU, UK and South Korea. Products with more than 1M MAU need a licence from Tencent. Outputs may not be used to improve other AI models (except Tencent's). Tencent claims no rights in outputs. Source disagreement elsewhere (third-party blogs call it non-commercial or fully open), so the licence text governs. — [LICENSE on GitHub](https://github.com/Tencent-Hunyuan/Hunyuan3D-2.1/blob/main/LICENSE)
- Generated-asset post-processing needs (triangle targets, pivots, hierarchy, collision, LODs, engine validation) are stated in an SEO-style summary. — [search summary: codesota TRELLIS.2](https://www.codesota.com/news/trellis-2-3d-generation)

### Inferences
- A Blender MCP style persistent session, or a warm Blender process that re-executes make.py, removes startup time. This is my inference. No source measured it.
- Numeric gates (bbox vs. reference cube/figure, poly count, component count, non-manifold) are deterministic and near-instant, so they can run before any render. The literature supports the need (VLMs miss spatial faults), not the speed gain, which is unmeasured.
- Hunyuan3D's EU/UK exclusion and AI-training-use restriction may matter to you depending on where you are. TRELLIS.2 (MIT) is the lower-risk base.
- Meshy, Tripo, Rodin are accessible via Blender MCP's `generate_3d`. Their terms were not checked.

### Gaps
- No measured data on speedups from low-res, workbench, caching, batching, or early human review. I did not find Blender Artists, Reddit or HN primary threads with numbers (the HN search found nothing relevant).
- Licences and commercial terms for Meshy, Tripo and Rodin were not researched.
- Eevee vs Workbench render timings: not found.

## 4. AI for animation, and Godot import

### Takeaway
Options are scripted/procedural rigs, text-to-motion models with Blender add-ons (licence caveats), and VAT baking for crowds. Godot imports glTF/GLB with Blender "Actions" mode, and animation libraries are a common way to share clips across a skeleton.

### Cited Findings
- Kimodo (NVIDIA) text-to-motion: weights are under the NVIDIA Open Model License plus the Meta Llama 3 Community License for the text encoder. The "AI Animation Forge" Blender add-on (GPL listing) connects to a local install, supports retargeting and game clips, requires Windows and an NVIDIA GPU with at least 6 GB. — [Superhive listing](https://superhivemarket.com/products/ai-animation-forge-); [Unreal forum](https://forums.unrealengine.com/t/altercode-text-to-anim-local-ai-text-to-animation/2838544). Third-party sources; unconfirmed against NVIDIA's own page.
- HY-Motion 1.0 (Tencent) with the "Motion Gen" Blender add-on (Blender 4.2+); the add-on says users must agree to the Tencent Community License and the Qwen License. — [Motion Gen page](https://haseebahmed295.github.io/motion_gen/index.html); [ai-search.io listing](https://ai-search.io/tool/hy-motion-10)
- Vertex animation textures: OpenVAT (Blender Extensions) bakes VATs through Geometry Nodes for Unity, Unreal and Godot. The Godot shader wants lossless EXR with mipmaps off. antzGames provides a Godot plugin extending MultiMeshInstance3D for instanced vertex animation, plus a Blender 4.x tool. The VAT Man is paid ($70 for Godot). VATs suit crowds because vertex movement does not follow bones. — [DigitalProduction](https://digitalproduction.com/2025/07/01/openvat-adds-vat-encoding-to-blender-real-time-asset-ready/); [Blender extensions](https://extensions.blender.org/add-ons/openvat/); [antzGames plugin listing](https://awesome.ecosyste.ms/projects/github.com%2Fantzgames%2Fgodot_vertex_animation_textures_plugin); [godotshaders](https://godotshaders.com/?p=16695); [Superhive VAT Man](https://superhivemarket.com/products/vatman/docs)
- Blender-to-Godot glTF practice: Animation mode "Actions" (one Godot animation per action); enable "Reset pose bones between actions" and "Optimize Animation Size"; keep Group Tracks enabled in Godot's import. Prefer GLB. — [Cinevva checklist (third-party, Sept 2026)](https://app.cinevva.com/guides/blender-to-godot-export-checklist)
- Forum practice: keep the rigged model in one file and export animations as separate files imported as animation libraries; use a humanoid bone map for humanoids, or disable bone renaming for identical skeletons; a T-pose and a root bone are recommended. — [Godot forum](https://forum.godotengine.org/t/3d-character-animation-workflow/105583/2); [Godot forum](https://forum.godotengine.org/t/advise-for-managing-characters-animations-in-the-long-run/86404)
- The Blender Agent Skills repo includes rigging, animation and Godot export skills. — [wiki](https://github.com/EL4CTEO/blender-skills/wiki)

### Inferences
- Scripted procedural animation (keyframes generated in bpy on a simple rig, with timings in a table) is checkable numerically, such as bone rotation ranges and loop continuity, and avoids model licences. This is my inference. I found no published agent workflow demonstrating it.
- Motion-generation models appear to need a local NVIDIA GPU and carry non-standard licences, so they are a poor fit for a CI-like loop on unknown hardware.

### Gaps
- Mixamo's current terms and API status: not found.
- Official Godot docs were not read (all Godot material above is community or third-party).
- No evidence of an agent-driven auto-rig workflow with measured results.
- MotionGPT: nothing found.

## 5. Published agent definitions, skills and CLAUDE.md for Blender or 3D work

### Takeaway
Skill bundles exist (EL4CTEO/blender-skills is the most complete, MIT), but I found no published orchestrator + maker + critic definitions matching your repo's structure beyond LL3M's paper architecture.

### Cited Findings
- EL4CTEO/blender-skills: 28 skills, MIT, Claude Code plugin marketplace install, `validate_skills.py` (spec/token-budget checks) and `run_tests.py` (67 headless tests). — [wiki](https://github.com/EL4CTEO/blender-skills/wiki)
- major-ai-skills "blender" SKILL.md: bpy scripting and headless batch rendering. — [unpkg](https://app.unpkg.com/major-ai-skills@2.3.0/files/skills/blender/SKILL.md)
- Further catalogue pages: [skillsdirectory alivirgo-blender](https://www.skillsdirectory.com/skills/alivirgo-blender), [implexa blender-bpy-enhanced](https://implexa.ai/s/clawhub/blender-bpy-enhanced) (listing pages only, not inspected, licences unknown).
- LL3M's six-agent role split (planner, retrieval, coder, critic, verifier, user feedback) is the clearest published template for role design. — [arXiv HTML](https://arxiv.org/html/2508.08228v1)
- A commentary on Claude Code's Blender plugin argues it speeds asset work but does not replace understanding of topology, rigging and performance. — [search summary via Hackaday/others](https://hackaday.com/2025/05/18/mcp-blender-addon-lets-ai-take-the-wheel-and-wield-the-tools)

### Inferences
- Reusable material to borrow rather than write: the asset-QA checklist (blender-asset-qa) and export/budget skills, and the LL3M critic/verifier split.

### Gaps
- Content of individual SKILL.md files was not read, so quality is unknown.
- No Blender Artists, r/blender or r/godot threads were retrieved, and no practitioner blog with iteration-time numbers. That evidence base is missing from these notes.
- Codex and GPT-specific Blender workflows were not separately found. The skills repo claims Codex compatibility only.
