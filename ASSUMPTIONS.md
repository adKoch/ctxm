# context-manager — assumptions & open design questions

Status: superseded by records once approved — REQ-001 (`records/discover/business-analysis/`) and ADR-001..008
(`records/design/architecture-management/`). Kept as the discussion log.
Each assumption is marked **[confirmed]** (stated by the user) or **[guess]** (mine, needs confirmation).

## Problem

- [confirmed] Many projects, POCs and side projects (e.g. a game plus an art-design side project for it).
- [confirmed] Lots of repeated agent / methodology / organizational context across them.
- [guess] Today this is handled by copy-paste — `~/projects/ai-directives` is literally "copy and adapt for specific project needs". Copies drift and improvements don't flow back.

## Product

- [confirmed] A dedicated storage app with both a GUI and a CLI.
- [confirmed] Stores Claude Code project structure files "and more".
- [confirmed] Stored items are combinable; the user chooses the combine order.
- [confirmed] Per-item conflict behaviour when the target file already exists: append (in chosen order), overwrite, or omit.
- [confirmed] Single owner, local-first, works offline; an optional hosted server syncs between machines (see round 4–5). [guess] Linux/NixOS.
- [guess] The library itself is a plain-files git repo (history, diff, backup for free) rather than a database.
- [guess] CLI comes first; the GUI is a front-end over the same core.

## Scope of "Claude Code project structure files" [guess]

- `CLAUDE.md`, `CLAUDE.local.md`, nested `CLAUDE.md`s
- `.claude/settings.json`, `.claude/settings.local.json`
- `.claude/agents/*`, `.claude/commands/*`, `.claude/skills/*/` (directories)
- hooks (live inside settings.json), `.mcp.json`
- "and more": possibly `AGENTS.md`/other agents' rule files, Taskfile, flake.nix, .envrc, docs templates

## Proposed core model [guess]

- **Fragment** — a stored unit (a file, a markdown section, a skill directory, a JSON patch).
- **Stack / profile** — an ordered list of fragments, e.g. `base + nix + hexagonal + gamedev`. Stacks can include stacks.
- **Strategy** per fragment per target path: `append` | `prepend` | `replace` | `skip-if-exists` | `deep-merge` (JSON) | `section-merge` (markdown by heading).
- **Apply** — materialize a stack into a project, writing a lockfile recording which fragment versions produced what.

## Decisions (round 2)

- [confirmed] The tool understands common file types and does smart operations on them (e.g. a smart append), not just raw concatenation.
- [confirmed] Needs a git-like history subsystem that tracks, for every applied file:
  the original (pre-apply) project file → the result after applying → any later changes.
- [confirmed] Edits made inside a project stay local. Nothing flows back to the library automatically.
- [confirmed] Works on any file, not just agent files. Mostly `.md`, but also `.toml`, `.properties`, `.ini` and similar.
  → [guess] So the product is a **general composable-file library**. Claude Code is the main use case, not a limit.

## Format handlers [guess]

| Format | Unit of merge | Smart append / merge |
|---|---|---|
| Markdown | heading section | append or replace per section; append into a matching heading instead of duplicating it |
| TOML / INI | table/section → key | add missing keys, override per key, keep comments |
| properties / .env | key | per key |
| JSON / YAML | object path | deep merge; arrays: union / append / replace |
| Plain text | line or block | append / prepend, optionally skip duplicate lines |
| Binary / unknown | whole file | replace / skip only |

- Type is detected by extension and can be overridden per fragment.
- Handlers must preserve formatting and comments (round-trip parsers), or the diffs become noise.

## History model [guess]

For each managed file, record three versions:
- **base**: the project file before the first apply (may be absent)
- **rendered**: the output of the last apply
- **current**: what is on disk now

Local edits = diff(rendered, current). On update: re-render, then a 3-way merge with
old `rendered` as base, `current` as ours and the new render as theirs.
Text files can use `git merge-file`; structured files merge per key.
Conflicts are flagged for the user and never silently overwritten.

## Decisions (round 3)

- [confirmed] History lives locally, inside each project (e.g. `.ctxm/`).
- [confirmed] Projects stay pinned. Changes arrive only through explicit operations such as `update`.
- [confirmed] Content shared between related projects (game + art side project) goes through a **template** in the library,
  not project-to-project links. Editing the template, then running one command, pulls the change into every project using it.
  → [guess] Data only flows library → projects. There is no dependency graph between projects.
- [guess] The library keeps a **registry** of which projects use which templates, so "update all users of template X" is possible.
  It is only an index (project paths); the history itself stays in each project.

## Operations draft [guess]

| Command | Does |
|---|---|
| `new` / `edit` | create or edit fragments and templates in the library |
| `apply <template>` | first apply to a project: record `base`, write `rendered`, register the project |
| `status` | per file: up to date / local edits / template has newer version / conflict |
| `diff` | local edits (rendered → current) or incoming changes (old → new render) |
| `update` | re-render + 3-way merge in one project; `--dry-run` shows the plan first |
| `update --all <template>` | the same across every registered project; prints a summary and stops on conflicts |
| `resolve` | mark a conflicted file as resolved |
| `unapply` | restore `base`, keeping local edits where possible |
| `promote` (later) | turn a local edit into a library fragment |

## Decisions (round 4)

- [confirmed] The GUI is a **web UI**. Two deployment modes:
  - a separately hosted server
  - the same server run locally, using local storage
- [confirmed] The web UI covers browsing, composing, status/diff and conflict resolution.
- [confirmed] Templates can be **joined into a new template** in one of two ways:
  - **link**: the new template references its sources and follows their updates
  - **copy**: a one-time snapshot that is quick to compose and then edit freely
- [confirmed] Whether `.ctxm/` is committed or gitignored is the user's choice per project. The tool must work either way.
- [confirmed] Projects pin templates to a library git commit. No separate version numbers.
- [confirmed] Variables use a dedicated templating engine.
- [confirmed] Language: Rust.

## Terminology [guess]

"Template" is overloaded (library composition vs. engine template). Proposal:
- **fragment**: one stored file or section
- **template**: an ordered composition of fragments and other templates (what projects apply)
- **variables**: values filled in by the templating engine at render time

## Templating engine [guess]

**MiniJinja** (Rust, Jinja2 syntax, by the author of Jinja2):
- loads templates at runtime (unlike Askama, which compiles them in)
- small, few dependencies, good error messages
- Jinja syntax is widely known and is what `copier` uses

Alternatives: Tera (heavier, also Jinja-like), Handlebars (logic-less, more limited).

Rules:
- **Opt-in per fragment.** Rendering is turned on per fragment (flag or `.j2` suffix), because plain md/toml often contains
  literal `{{ }}` (GitHub Actions `${{ }}`, Hugo, other templates).
- **Render first, then merge.** The 3-way merge always works on rendered text.
  Changing a variable is treated like a template update: re-render, then 3-way merge.
- **Variable precedence:** template defaults < joined/parent template < project values (stored in `.ctxm/`).
  Built-ins such as `project.name` and `project.path`.

## Template joining [guess]

- **Link:** stored as a reference list `[{template, mode, order}]`. Needs:
  - cycle detection
  - de-duplication when two linked templates share a source ("diamond")
  - overrides on top of linked content (strategy per fragment)
- **Copy:** fragments are copied into the new template. It records `forked-from: <template>@<commit>`
  so you can later diff against the original, but it does not follow it.
- The resolved (flattened) result of a template must be previewable in the UI before applying.

## Architecture [guess]

- Rust workspace, hexagonal:
  - `core`: model, format handlers, render, merge, history
  - ports: `LibraryStore`, `ProjectFs`
  - adapters: local git library, remote HTTP library
- `server`: axum REST API, serves the web UI, owns a git-backed library
- `cli`: talks to a local library directly, or to a remote server over HTTP
- **Key constraint:** a hosted server cannot reach project directories on other machines.
  - Apply, update and status must run where the project lives (CLI, or the local server).
  - In hosted mode the web UI manages the library, and the CLI reports project state back
    (registry: machine + path + pinned commit + status).
- Hosted mode needs authentication. Local mode can bind to localhost only.

Candidate crates:
- `minijinja`: templating
- `gix` or `git2`: library repo
- `toml_edit`: TOML, keeps formatting
- `pulldown-cmark` or `comrak`: Markdown with source offsets
- `diffy`, or shell out to `git merge-file`: 3-way merge
- `axum`: server
- `clap`: CLI

Format-handler risk: Rust has no solid YAML parser that keeps comments, and INI/JSON keeping formatting is weak.
Plan for custom lightweight handlers there.

## Decisions (round 5)

- [confirmed] Front-end: Svelte + CodeMirror (its merge view handles conflicts).
- [confirmed] The hosted server is single-owner for now. Multi-user is out of scope.
- [confirmed, future] **Subscriptions:** the library is made of sections, either local or subscribed remote sources
  (URL + credentials) that sync with the remote.
- [confirmed] Conflicts can be resolved in the hosted web UI, if that can be made safe enough (see Security).
- [confirmed] Must work offline.

## Library = git clones, remotes = sync [guess]

Offline support and subscriptions both suggest one model:
- The local library is always a git repo on disk. Every operation works offline against it.
- The hosted server is just another git remote, plus the web UI and API. Sync means push/pull.
- A subscription is a read-only git remote mounted under its own namespace, e.g. `local/...` and `sub/<name>/...`.
  Sync means fetch.
- To change subscribed content, copy it into `local/` (template join by copy).
- A pin is `(source, commit)`, so projects can pin subscribed templates too.
- Credentials live in the OS keyring (`keyring` crate) or environment variables, never in the library repo or `.ctxm/`.
- Offline edits to the library on two machines can conflict on sync. Handle it like git:
  reject the push, then pull + merge (the same merge UI can be reused).

## Security [guess]

Main risk: **managed files can execute code.**
- Claude Code `settings.json` hooks run shell commands.
- `.mcp.json` starts processes.
- Taskfiles, `.envrc` and scripts all run code.

So a compromised hosted server or subscribed source can get code to run on every machine that applies from it.

Mitigations:
- Nothing is written to a project without a local, reviewed step. `update` shows the diff and asks for confirmation.
  A server-side resolution is only a *proposal*; the CLI pulls it and the user approves it.
- Changes that can run code are flagged prominently in diffs: hooks, permissions, MCP servers, executable files, `.envrc`.
  Optional policy: never auto-accept these from subscriptions.
- Uploading project file contents for web conflict resolution is limited to managed files.
  A denylist (`.env`, `*.key`, ...) plus secret-pattern detection blocks uploads.
- Hosted server: HTTPS, authentication (token or passkey), and a per-machine CLI token that can be revoked.

## Decisions (round 6)

- [confirmed] Hosted conflict resolution: the server **proposes**; the CLI pulls it and applies it after local review.
  There is no agent on each machine that the web UI can write to.
- [confirmed] Working name: `ctxm`.

## MVP scope [confirmed]

In:
- local git-backed library (`local/` section only)
- `core`: fragments, templates (join by link + copy), MiniJinja rendering, 3-way merge, per-project history in `.ctxm/`
- format handlers: Markdown (heading sections), TOML (`toml_edit`), plain text, whole-file (replace/skip)
- CLI: `apply`, `status`, `diff`, `update` (`--dry-run`, `--all <template>`), `resolve`, `unapply`
- local server + Svelte/CodeMirror web UI: browse, compose, preview the flattened template, status/diff, merge/resolve
- review step and highlighting for changes that can run code (hooks, MCP, executables)

Later:
- hosted server + auth + per-machine tokens, push/pull sync, server-proposed resolutions
- subscriptions (`sub/<name>/`), credentials in the OS keyring
- INI, properties, JSON, YAML handlers
- `promote`

## Working on this project: workflow proposal [guess, pending approval]

Based on `~/projects/gamedev/playground` (Leader + subagents, records, wiki, rules), scaled down for a solo Rust tool
in its design phase.

Adopt now:
- **Leader** main session: discusses, records decisions, plans tasks, dispatches. Never writes code.
  Resume point: `agents/leader/progress.md`.
- **Subagents** `worker`, `reviewer`, `tester`, with the same message formats
  (Submission / Review / Exception), the 3-round limits and the process-hygiene rule (ADR-013 there).
- **Records:** REQ (owner-approved requirement, quoting the owner) and ADR (decision + owner's words + date).
  This file becomes REQ-001 + ADR-001..n once the design settles.
  Task items use the playground template: what/why, Gherkin ≤5, `scope:`, out of scope.
- **Rules:**
  - `.claude/rules/clean-code.md` adapted to Rust and Svelte paths
  - `verification.md` with two tiers: minimal (fmt, clippy, unit tests) and full (+ e2e CLI/web)
- **Golden vectors** for merge handlers: data-driven cases (`base/ours/theirs/strategy → expected`) under
  `tests/vectors/<format>/`. They are the main safety net for the core.
- **Proposed-corrections inbox** + campground rule.
- **Nix flake** dev env; every command is a script or task.

Defer:
- librarian + wiki: until there is code to describe
- Planner session, timings
- release candidates and branch-per-release: single `main` + task branches until there is a first usable release
- contract tasks: when the REST API between server and web UI appears (OpenAPI as the contract)

Dogfooding:
- The playground's files are the first real library content. Splitting its CLAUDE.md into
  generic fragments ("Your role: Leader", task template, dispatch rules) and project ones ("Project")
  is a test case for Markdown section-merge.
- Once `ctxm` can apply templates, this project's own `.claude/` should be applied by `ctxm`.

## Open questions (next round)

1. Template manifest format: TOML (`template.toml` listing fragments, order, strategy, link/copy sources, variable defaults)?
2. `.ctxm/` layout: lockfile (pins, variables, managed files) + stored `base`/`rendered` copies, or a small embedded git repo?
3. Default strategy per format when the target file already exists (e.g. Markdown → section-merge, TOML → key-merge, other → skip)?
4. How fragments target paths: a fragment declares its destination path, or the template maps fragments to paths?
