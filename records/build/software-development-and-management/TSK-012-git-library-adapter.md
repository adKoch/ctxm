---
id: TSK-012
title: Git library adapter — read templates and fragments at a pinned commit, list templates
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-012-git-library-adapter
depends_on: [TSK-010]
scope: [Cargo.toml (members, dependency lines), Cargo.lock, flake.nix, flake.lock, crates/library-git/**, crates/core/src/library/store.rs, crates/core/src/library/tests/memory_store.rs, tests/fixtures/library/**, docs/setup.md, wiki/pages/architecture/**, wiki/pages/core/library/**]
wiki:
  - wiki/pages/core/library/storage-and-pins.md   # sections local/ and sub/, pins, offline rule
  - wiki/pages/core/library/templates.md   # fragment and target path rules the adapter hands to the core
  - wiki/pages/architecture/workspace.md   # where an adapter crate sits; dependency direction
  - wiki/pages/development/rust-workspace.md   # adding a member crate, workspace dependencies (ADR-012)
  - wiki/pages/development/working-in-worktrees.md   # Cargo.lock merges with parallel tasks; shell limits
  - wiki/pages/testing/library-path-probes.md   # path and symlink inputs worth trying on the adapter
  - wiki/pages/testing/tiers.md   # what the tester runs, including PATH stripped of git
  - wiki/pages/glossary/library-terms.md   # section, pin, subscription
rounds: { review: 3/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 2; git2 with vendored libgit2 approved in ADR-009)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/template-toml.md   # closest model: the LibraryStore port as built in TSK-010, layout the core expects, canonical paths
- wiki/pages/architecture/ports-and-adapters.md   # ADR-002/009 rules, current LibraryStore methods, in-memory test store
[worker]
- wiki/pages/core/library/storage-and-pins.md   # local/ section, git2 with vendored libgit2, no git binary

## Goal
The library lives in a git repository on disk, and ctxm reads a template — its `template.toml`, its linked templates
and its fragments — exactly as it was at a pinned commit, without any `git` installed (ADR-005, ADR-009).

## Acceptance criteria
```gherkin
Scenario: a template is read at a pinned commit
  Given a library repository where template "rust" changed after commit C1
  When the template is flattened through the adapter pinned to C1
  Then the result is the template as it was at C1, and fragment contents are C1's bytes

Scenario: the working tree does not leak in
  Given uncommitted changes and untracked files in the library's working tree
  When the adapter reads at the current commit
  Then it sees only committed content

Scenario: templates are listed
  Given a library with several templates
  When the templates at a commit are listed
  Then every template name in the library's `local/` section is returned, sorted

Scenario: a missing commit or repository is a clear error
  Given a path that is not a git repository, or a commit that does not exist
  When the adapter is opened
  Then the error names the path or the commit, and nothing is read

Scenario: no git needed at run time
  Given a system where the `git` binary is not on PATH
  When the adapter tests run
  Then they pass
```

## Constraints
- A new adapter crate (e.g. `crates/library-git`) implementing the core's `LibraryStore` port; the core stays free
  of git (ADR-002). Widen the port as needed (read a fragment's bytes, list templates) and keep the in-memory test
  store in step.
- `git2` with `vendored-libgit2` and default features off (no HTTPS/SSH — no OpenSSL; remotes come later), ADR-009.
  Add what the flake needs to build it (C toolchain, `pkg-config`/`cmake` only if required) and say so in
  `docs/setup.md`. Other dependencies per ADR-012.
- Library layout on disk: decide and document it (e.g. `local/templates/<name>/template.toml`,
  `local/fragments/<path>`); paths reaching the adapter are already canonical (TSK-010).
- Template identity only needs the `local/` section in 0.1; keep the "section joins identity" note for the
  subscriptions task.
- Tests build throwaway repositories with `git2` itself, not the `git` binary.

## Out of scope
- Join by copy and writing to the library (TSK-022); remotes, sync, subscriptions; symlink handling beyond refusing
  to follow a symlink out of the library (state what you do).

## Testing notes
The reviewer can run the adapter tests with `PATH` stripped of `git`.

## Release notes
ctxm reads its library from a git repository at a pinned commit, with no git installation needed.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 2). Join by copy split out to TSK-022. Can run in
  parallel with TSK-011.
- 2026-10-11: librarian references batch 9009bb0 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), in parallel with the other task of this pair.
- 2026-10-11: submission 29ceb07 on task/TSK-012-git-library-adapter. Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — the port sits in store.rs, and link and fragment paths are canonical and relative to the section; the fixture shape (templates/<name>/template.toml, fragments/<path>) is what the adapter's tests copy under local/
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — core knows no adapters, ADR-009 forbids the git binary, and the in-memory store lives with the tests, so the adapter needs its own repositories
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — the local/ section, git2 with vendored libgit2, no git install needed, and every operation works offline
  Wiki: read wiki/pages/architecture/workspace.md, wiki/pages/development/rust-workspace.md, wiki/pages/development/working-in-worktrees.md, wiki/pages/testing/library-path-probes.md, wiki/pages/core/library/templates.md
  Wiki: updated wiki/pages/architecture/ports-and-adapters.md (widened port, adapter location, covers), wiki/pages/architecture/workspace.md (adapter crate placement, covers), wiki/pages/core/library/storage-and-pins.md (new section "The git adapter", covers), wiki/pages/core/library/template-toml.md (port methods)
  Wiki: saved ~10 min (working-in-worktrees.md) — it told me about the one-command-per-call shell limit and where to put logs; ports-and-adapters.md saved ~5 min
  Wiki: cost ~3 min (finding where to run a git-less PATH test; worked out with nix develop and a small script)
  Dependency: git2 0.20 (default-features = false, features = ["vendored-libgit2"]) — read the library repository without the git binary (ADR-009; owner-approved there) — alternatives: gitoxide/gix (pure Rust, but ADR-009 chose git2), shelling out to git (forbidden by ADR-009) — adds 38 lock entries including ctxm-library-git itself: libgit2-sys 0.18.8 (libgit2 1.9.7 built from source), libz-sys, cc, pkg-config, vcpkg, shlex, jobserver, find-msvc-tools, url, idna and the ICU/zerovec chain (about 20 crates), log, smallvec, percent-encoding; MIT/Apache-2.0, with libgit2 itself GPLv2 plus linking exception; build impact: C compilation of libgit2 (about 20 s first build) with the existing nix C toolchain, no OpenSSL and no SSH; documented in docs/setup.md. Per ADR-012 this is a C/native build; the owner already approved it in ADR-009.
  Dependency: tempfile (already in the workspace) — dev-dependency of ctxm-library-git for throwaway repositories — no new transitive crates.
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (2 blocking: `open_at` accepts any revspec, so a branch named like a short id silently pins the wrong commit; 4-argument free function. Non-blocking: listed names unchecked; existence check inflates whole blobs; zlib static only by accident; unescaped paths in errors; setup doc. Probe matrix: index/untracked/working tree never show, symlinks and submodules refused/missing, core has no git dependency). Reviewer's lines:
  Dependency: git2 0.20 (vendored-libgit2, default features off) — owner — 39 new lock entries (≈21 ICU4X via url/idna, no feature to drop url); C build of libgit2 1.9.7 + zlib; license: libgit2 is GPLv2 with linking exception, bundled xdiff LGPL-2.1+ always compiled, PCRE2 BSD (notice), zlib/sha1dc/llhttp/wildmatch permissive; a single binary needs a THIRD-PARTY-NOTICES file; static LGPL code may bring relinking/source obligations while the repo is private. Options: (a) accept + a notices task before the first binary release; (b) also pin `idna_adapter` (=1.0.0 ASCII-only or ~1.1 smaller backend) to drop ≈20 ICU crates; (c) revisit gix (changes ADR-009).
  Dependency: tempfile (dev-dependency of ctxm-library-git) — accepted — already accepted (ADR-012 decision 5); no new crates.
  Wiki: must-read wiki/pages/core/library/template-toml.md — paths reaching the store are canonical, and errors and the preview print names escaped (used for findings 3 and 6)
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters and the git adapter uses git2, never the git binary (checked with `cargo tree -p ctxm-core` and the git-less run)
  Wiki: read wiki/pages/development/working-in-worktrees.md, wiki/pages/testing/library-path-probes.md, wiki/guidelines.md, wiki/pages/development/rust-workspace.md; records ADR-002, ADR-005, ADR-009, ADR-010, ADR-012
  Wiki: missing — how libgit2 resolves revspecs (refs shadow short ids), and the license of vendored C code behind a "MIT OR Apache-2.0" -sys crate; notes in agents/reviewer/git-adapter-probe-matrix.md
  Wiki: saved ~10 min (working-in-worktrees.md: probe crate recipe and log location)
  Wiki: cost ~10 min (checking libgit2-sys's bundled C licenses and how zlib gets linked)
  Proposed: records/build/software-development-and-management/proposed/rust-workspace-members-stale.md
- 2026-10-11: Leader: dependency `git2` marked owner → asked the owner before merge. Meanwhile the worker fixes findings 1–7 (all cheap and adapter-specific); the dependency stays as it is until the owner decides.
- 2026-10-11: resubmission 9823efc (2 blocking fixed; 3–7 done; git2 unchanged pending the owner). Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — `check_relative` defines the canonical name form, which is why listing now filters with it
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the adapter implements the core's port and the core stays free of git
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — a pin is a (source, commit) pair, which is why `open_at` takes commit ids only
  Wiki: updated wiki/pages/core/library/storage-and-pins.md (commit-id-only pins and the new error variants, the filtered listing, existence without loading, static zlib)
  Wiki: read wiki/pages/testing/library-path-probes.md
  Wiki: saved ~5 min (storage-and-pins.md, which keeps the adapter facts in one place)
  Dependency: libz-sys 1 (default-features = false, features = ["static"]) — only to link zlib statically at all times, so no system libz.so is needed (finding 5, ADR-009 decision 1) — alternative: `LIBZ_SYS_STATIC=1` in the shell or `.cargo/config.toml` — transitive deps: none new, it was already in the tree via `libgit2-sys` — license MIT/Apache-2.0 — build impact: none beyond the existing static zlib build.
  Dependency: git2 0.20 (vendored-libgit2, default features off) — unchanged since round 0, awaiting the owner's decision on `idna_adapter` and the rest.
- 2026-10-11: dispatched to reviewer, review round 2 (merge waits for the owner's git2 decision).
- 2026-10-11: owner decision on git2 ("lets go with b", ADR-013): keep git2; pin `idna_adapter` (prefer ~1.1, else =1.0.0) in this task; notices go to TSK-021. Sent to the worker after review round 2.
- 2026-10-11: review round 2: PASS (merge waits for the owner's git2 change). Non-blocking: libgit2's reason dropped from `NotARepository`; long wiki line; libz-sys version not in the workspace table. Reviewer's lines:
  Dependency: libz-sys 1 (default-features = false, features = ["static"]) — accepted — already in the tree via libgit2-sys (no new crate, one lock edge); MIT/Apache-2.0 (zlib: Zlib); makes the static zlib link deterministic (checked with pkg-config visible: `static=z` only; `readelf -d` shows only libgcc_s, libc, ld-linux).
  Dependency: git2 0.20 (vendored-libgit2, default features off) — owner — unchanged since round 1 (owner decided option b on 2026-10-11, ADR-013).
  Wiki: must-read wiki/pages/core/library/template-toml.md — `check_relative` is the canonical form and names print escaped; I probed the listing filter and the escaped error paths against it
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters; this round changes no core files, and the adapter still runs with no `git` binary
  Wiki: read wiki/pages/core/library/storage-and-pins.md (the edited adapter section), wiki/pages/development/working-in-worktrees.md, wiki/pages/development/rust-workspace.md; task Log (Leader's round-1 decisions)
  Wiki: also used agents/reviewer/git-adapter-probe-matrix.md (my round-1 notes; added the pkg-config/zlib recipe)
  Wiki: saved ~10 min (agents/reviewer/git-adapter-probe-matrix.md: probe crate and revspec cases ready to re-run)
  Wiki: cost ~5 min (making pkg-config and a system zlib visible inside nix develop to test the zlib link mode)
- 2026-10-11: sent to the worker: the ADR-013 `idna_adapter` pin plus round-2 suggestions 1–3; a short review round 3 of that change follows before merge.
- 2026-10-11: follow-up c0e8270 (merge of main; `idna_adapter ~1.1` pinned — crates added vs main 39 → 23, ICU4X gone, non-ASCII hostnames still supported; libgit2 reason kept; libz-sys in the workspace table). Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — `check_relative` and the canonical name form; I merged the port paragraph with main's version
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the adapter implements the core's port and the core stays free of git
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — the adapter facts live in this page, to which I added the idna pin, the before/after crate counts and the non-ASCII hostname behaviour
  Wiki: updated wiki/pages/core/library/storage-and-pins.md, wiki/pages/core/library/template-toml.md
  Wiki: saved ~3 min (storage-and-pins.md)
  Wiki: cost ~4 min (a shell guard refused `sed` scripts with `r` or ranges, so I fell back to Edit)
  Dependency: idna_adapter ~1.1 (resolved 1.1.0) — pinned only to keep the ICU4X crate chain out of the tree (ADR-013); net 39 → 23 `+name` lines against main; MIT/Apache-2.0; no new native build.
  Dependency: libz-sys 1 (static feature) — now in `[workspace.dependencies]`.
  Dependency: git2 0.20 (vendored-libgit2, default features off) — kept per ADR-013.
- 2026-10-11: dispatched to reviewer, review round 3 (the ADR-013 follow-up and the merge).
- 2026-10-11: review round 3: PASS, no findings (merge replayed read-only: nothing lost; idna_adapter 1.1.0, no ICU4X, 23 new lock entries vs main; zlib static). Reviewer's lines:
  Dependency: idna_adapter ~1.1 (resolved 1.1.0) — accepted — carries out ADR-013 decision 2; 39 → 23 new lock entries; new crates idna_mapping, unicode-bidi, unicode-normalization, tinyvec, unicode-joining-type, all permissive; keeps UTS 46 for non-ASCII hostnames; no native build.
  Dependency: libz-sys 1 (static feature) — accepted — unchanged apart from moving to `[workspace.dependencies]`.
  Dependency: git2 0.20 (vendored-libgit2, default features off) — accepted per ADR-013 (owner decision, option b); notices and LGPL xdiff obligations go to TSK-021 before any binary is distributed.
  Wiki: must-read wiki/pages/core/library/template-toml.md — the port paragraph after the merge keeps main's wording and lists the widened port; canonical names still filter the listing
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters; `cargo tree -p ctxm-core` still has no git or idna crate
  Wiki: read wiki/pages/core/library/storage-and-pins.md (the idna pin and crate counts match the lock), records ADR-013, task Log
  Wiki: also used agents/reviewer/git-adapter-probe-matrix.md (added how to replay a worker's merge read-only with `git merge-tree`)
  Wiki: saved ~10 min (agents/reviewer/git-adapter-probe-matrix.md: nogit script and lock checks ready to re-run)
  Wiki: cost ~3 min (working out how to check a merge commit's conflict resolutions without touching the worktree)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
