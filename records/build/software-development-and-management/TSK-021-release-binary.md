---
id: TSK-021
title: "Release binary: one `ctxm` from `nix build`, with third-party notices"
status: completed
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-021-release-binary
depends_on: []
scope: [flake.nix, flake.lock, Cargo.toml (profile and workspace settings only), crates/*/Cargo.toml (feature and build settings only), crates/server/build.rs (only if the Nix build needs it), THIRD-PARTY-NOTICES (new), scripts/** (a packaging or notices script and its check), docs/** (packaging and install docs), wiki/pages/development/**, wiki/pages/architecture/workspace.md]
wiki:
  - wiki/pages/development/scripts.md   # check.sh must run the notices check; when to run which script
  - wiki/pages/development/wiki-pages.md   # the scope includes wiki pages: form and word limits
  - wiki/pages/server/local-server.md   # how `ctxm serve` serves web/dist, which the binary must embed
  - wiki/pages/development/rust-workspace.md   # workspace and dependency conventions (Cargo settings)
  - wiki/pages/testing/probes/cli-binary-probes.md   # probing the built binary from outside
  - wiki/pages/testing/probes/server-probes.md   # starting and stopping `serve` for the clean-system run
  - wiki/pages/development/working-in-worktrees.md   # building and running inside a task worktree
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, packaging; ADR-009, ADR-010, ADR-013)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/web-toolchain.md   # how the web UI is built from the flake and what lands in web/dist
- wiki/pages/architecture/workspace.md   # ADR-009: one binary, git2 with vendored libgit2, no git at run time

[worker, reviewer]
- wiki/pages/development/scripts.md   # the notices check goes into scripts/check.sh (minimal tier, under 5 minutes)

## Goal
`nix build` produces the one `ctxm` binary that is released: it holds the web UI, runs on a clean Linux system with no
git, libgit2, Node or other tool installed, and ships with a `THIRD-PARTY-NOTICES` file that meets every license of
what it contains, including libgit2's bundled C components and the LGPL `xdiff` obligation (ADR-009, ADR-010,
ADR-013 decision 3).

## Acceptance criteria
```gherkin
Scenario: one binary from the flake
  Given a fresh checkout
  When `nix build` runs
  Then it produces a `ctxm` binary built from the pinned inputs only (no network beyond the flake's inputs and lock
    files), with the web UI embedded, and `ctxm serve` serves the UI from it

Scenario: it runs on a clean system
  Given a Linux system or container with no git, libgit2, Node or Nix store paths
  When the built binary runs `library init`, `apply`, `update`, `status` and `serve`
  Then each works, and the binary's dynamic dependencies (if any) are only what such a system has; the binary's size
    and how this was checked are written down for the RC record

Scenario: third-party notices are complete
  Given the binary's Rust crates, libgit2 and its bundled components, and the web UI's npm packages
  When `THIRD-PARTY-NOTICES` is read
  Then it holds each one's license text and copyright notice, it is generated or checked by a script that fails when
    a dependency is added without a notice, and that check runs in `scripts/check.sh`

Scenario: the LGPL xdiff obligation is settled
  Given libgit2's bundled `xdiff` (LGPL-2.1+)
  When the release's documents are read
  Then they say how the obligation is met (for example, the offer of source and how to relink), in words the RC record
    can quote
```

## Constraints
- Static linking where practical (ADR-009); the choice and its trade-off are written down.
- New dependencies or tools (for example a license-collection tool) per ADR-012: the reviewer decides, impactful ones
  go to the owner.
- No change to what the binary does; `scripts/check.sh` stays the minimal tier and stays under 5 minutes.

## Out of scope
- macOS and Windows builds; signing; distribution channels and install scripts beyond the docs.

## Testing notes
Build with `nix build`; run the result in a minimal container (or `env -i` on a system without the dev shell) with a
temporary home; list its dynamic dependencies; remove one notice and check the notices check fails.

## Release notes
ctxm ships as a single binary with its third-party notices.

## Log
- 2026-10-13: written in full by the Leader from the release plan's packaging section. Milestone 5, wave 1, in
  parallel with TSK-048 and TSK-049.
- 2026-10-13: librarian batch e1f9a03 set `wiki:` and Must read. Dispatched to worker (worktree), milestone 5 wave 1. Leader on the flags: TSK-021 kept as one task (one coherent packaging change, no code overlap); it writes the packaging page the wiki lacks.
- 2026-10-13: submission 0882a44 on task/TSK-021-release-binary (static musl `ctxm` from `nix build .#ctxm`, 7.1 MB
  stripped, no NEEDED/INTERP; `nix build .#release-source` source archive 17.6 MB for LGPL 2.1 §6(a); notices from
  cargo-about + scripts, `check-notices` in check.sh; clean busybox container run ok; relink from the archive ok).
  Worker's lines:
  Wiki: must-read wiki/pages/development/web-toolchain.md — Vite writes into node_modules, so it must be a real folder of links into the store; the sandbox build of web/dist does the same
  Wiki: must-read wiki/pages/architecture/workspace.md — ADR-009: no git or libgit2 at run time; git2 with vendored libgit2 and static zlib, which is why only musl/libc was left to make static
  Wiki: must-read wiki/pages/development/scripts.md — check.sh is the minimal tier; check-notices added as its last step, whole run 2 min 25 s
  Wiki: also used wiki/pages/server/local-server.md (build.rs embeds web/dist or nothing), wiki/pages/testing/probes/cli-binary-probes.md (isolated HOME, stdin answers for apply), wiki/pages/development/working-in-worktrees.md (tmp-task, one command per call)
  Wiki: created wiki/pages/development/packaging.md
  Wiki: updated wiki/pages/development/README.md, wiki/pages/development/scripts.md, wiki/pages/development/web-toolchain.md, wiki/pages/architecture/workspace.md
  Wiki: cost ~10 min (the agent shell refuses commands containing "eval", "source" or git inside sh -c; workarounds written in packaging.md under Gotchas)
  Dependency: cargo-about 0.9.0 (nixpkgs, dev shell only; not linked into the binary) — collects the crates' license texts offline from the local crate sources, for THIRD-PARTY-NOTICES and its check — alternatives considered: a hand-written cargo-metadata scraper (would have to redo SPDX expression handling and license-file detection) and cargo-deny (checks licenses but writes no notices file) — license MIT OR Apache-2.0 (Embark Studios); one prebuilt binary from the binary cache, no new crates in Cargo.lock, adds about 10 s to check.sh
  Dependency: nixpkgs pkgsStatic musl toolchain (already in the pinned nixpkgs input; no new flake input) — the static release build — alternative considered: a glibc build with a patched interpreter (not portable to older glibc) — musl is MIT, fetched from the binary cache, about 130 MiB in the Nix store, used only by `nix build`
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1 PASS on 0882a44 (resumed after a usage stop). Non-blocking: aarch64 declared but
  unbuilt (docs/packaging.md:3, about.toml:3); "6(a)/(d)" wording (libgit2.txt:16, packaging.md:53); Rust std
  notice is static text (RC trade-off). The reviewer's note write was declined, not retried. Reviewer's lines:
  Dependency: cargo-about 0.9.0 — accepted — dev-shell tool only, not linked into the binary. MIT OR Apache-2.0, a prebuilt binary from the pinned nixpkgs, no change to Cargo.lock, a few seconds of check time. The alternatives are a hand-written scraper (redoing SPDX handling and license-file detection) or cargo-deny (writes no notices file). It runs offline under `--frozen`.
  Dependency: nixpkgs pkgsStatic musl toolchain — accepted — already in the pinned nixpkgs input with no new flake input, used only by `nix build`. musl (MIT) is linked into the binary and its notice is in the file. It is what ADR-009 asks for (static where practical). The cost is ~130 MiB in the store and a slower allocator, which is written down. The glibc alternative is not portable to older systems.
  Wiki: must-read wiki/pages/development/web-toolchain.md — node_modules must be a real folder of links into the store because Vite writes into it; the flake's webDist does the same
  Wiki: must-read wiki/pages/architecture/workspace.md — ADR-009: one binary, git2 with vendored libgit2 and no git at run time; checked: static-pie, no NEEDED, runs under env -i
  Wiki: must-read wiki/pages/development/scripts.md — check.sh is the minimal tier and must stay under 5 minutes; check-notices added as its last step and the run passed
  Wiki: also used wiki/pages/testing/probes/server-probes.md (start serve with env -i and a temporary HOME, stop it by the PID from ss -ltnp)
  Wiki: missing — a probe recipe for the release binary and the LGPL relink check (nix build with an out-link in tmp-task, unpack the archive, change an xdiff file, offline cargo build with an empty CARGO_HOME). My note for the librarian was declined, so it is not written.
  Wiki: saved ~5 min (testing/probes/server-probes.md)
- 2026-10-13: merged into main. LGPL distribution choice (source archive vs §6(c) written offer) open with the
  owner for the RC record; the two wording suggestions follow that choice.
- 2026-10-13: owner chose the source archive for LGPL 2.1 ("Source archive (Recommended)"); wording and aarch64 suggestions → TSK-053.
