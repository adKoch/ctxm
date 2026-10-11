---
id: ADR-002
title: Rust workspace with a hexagonal core, a CLI and an axum server; Svelte + CodeMirror web UI
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
superseded_in_part_by: ADR-012 (decision 4, dependency confirmation)
---
## Context
The owner wants a CLI and a web UI, run either against a local server with local storage or a separately hosted
server, and named Rust as the default language.

## Decision
1. **Rust workspace**, hexagonal:
   - `core`: the model (fragments, templates, strategies), format handlers, rendering, merging, history. It knows no
     adapters.
   - ports: `LibraryStore` (the library), `ProjectFiles` (a project's files and `.ctxm/`).
   - adapters: a local git library; later a remote HTTP library.
   - `cli` (clap): works on a local library directly, or (later) talks to a server.
   - `server` (axum): REST API, serves the web UI, owns a git-backed library.
2. **Web UI:** Svelte + CodeMirror (its merge view for conflicts), built by the flake's Node toolchain, served by the
   server.
3. **Apply, update and status always run where the project lives** (the CLI, or a server running on that machine).
   A hosted server cannot reach project folders on other machines; the CLI reports project state to it.
4. Candidate crates, each confirmed by the task that adds it: `minijinja`, `toml_edit`, `pulldown-cmark` or
   `comrak`, `gix` or `git2`, `diffy` or `git merge-file`, `axum`, `clap`.

## Consequences
- Local and hosted modes differ only in the adapter behind the same core.
- Two toolchains (Rust and Node) in the flake; Node arrives with the first web UI task.
- Rust has no solid comment-preserving YAML parser and weak INI/JSON options: those handlers (not in 0.1) will be
  custom.

## Owner's words
- "Let's make it a webui with a separately setup hosting server with an alternative of running the server locally
  connected to local storage." (2026-10-11)
- "Let's do rust as our go to" (2026-10-11); "Svelte code mirror" (2026-10-11).
