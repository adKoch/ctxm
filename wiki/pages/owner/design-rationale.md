---
covers: []
reviewed: 2026-12-13
---
# Design rationale and rejected alternatives

Key "why X over Y" decisions and explicitly rejected directions recorded in `ctxm/discussions/` and ADRs, so future
work does not re-litigate settled choices.

## Templates, presets and multi-instance identity (2026-12-13)
- **Chosen:** template composition + strict MiniJinja variables + named composable variable presets + rendered
  `target` paths (`[template] format = 2`), with structured instance identity (`template` + `presets` in core, lock,
  draft and API) and `-p`/`--preset` as primary CLI input (`template(p1,p2)` for display/porcelain and optional quoted
  shorthand).
- **Rejected:** a template interface or inheritance type system. Reason: too heavy; composition with variables and
  presets achieves multi-tool reuse cleanly without duplicating domain templates.
- **Rejected:** making `template(p1,p2)` syntax the primary structural or CLI mechanism. Reason: the owner intended
  `()` mainly for visual clarity; shell quoting makes `-p`/`--preset` cleaner for daily CLI use
  (`ctxm/discussions/2026-12-13-target-rendering-presets-multi-instance.md`).

## Template versions and `@` parsing (2026-11-20)
- **Chosen:** `x.y` or `x.y.z` with optional `-suffix` (letters, digits, `-`, `.`), sorted by numeric base first then
  most recently updated; only the last `@` splits a version, so template names may contain `@`; commit-hash pins remain
  available alongside versions (REQ-010 amendment 1).
- **Rejected:** forbidding `@` in template names or blocking version-shaped `@` segments in names. Reason: avoid
  blocking unexpected real-world naming cases when common sense suffices.

## Rendering (ADR-007)
- **Chosen:** MiniJinja with opt-in `render = true` in `template.toml`; render before merge.
- **Rejected:** Askama, Tera, Handlebars (runtime loading and Jinja syntax favoured MiniJinja) and `.j2` filename
  suffixes (`../core/rendering/j2-suffix.md`). Opt-in is required because fragments often hold literal `{{ }}` (such as
  GitHub Actions).

## Architecture, single binary and toolchain (ADR-002, ADR-009, 2026-11-20..22)
- **Chosen:** hexagonal Rust workspace with embedded `libgit2` and embedded Svelte `web/dist/` compiled to one static
  musl release binary; offline RustSec and GitHub advisory databases pinned in `flake.lock`; Chromium and advisories
  kept outside the default dev shell; `util-linuxMinimal` exposed by store path only (not on `PATH`); browser check
  uses a pipe to Chromium instead of a TCP port.
- **Rejected:** shelling out to the `git` binary (breaks single-binary portability); online advisory fetches during
  review (offline-first, direct-only refresh); putting full `util-linux` on `PATH` (shadows host setuid binaries like
  `mount` and `chsh`); keeping `ai-directives` in sync with `ctxm-templates` (`2026-11-30-template-home.md`:
  "Leave it").

## Review safety and exit codes (ADR-008, 2026-11-20)
- **Chosen:** review-before-write with code-running marks; exit 2 reserved strictly for `conflicts-left` (empty
  release exits 1); local server may write web conflict resolutions while hosted server will only propose.

See `vision-and-taste.md`, `profile.md` and `../architecture/README.md`.
