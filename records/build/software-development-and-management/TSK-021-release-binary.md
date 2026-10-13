---
id: TSK-021
title: "Release binary: one `ctxm` from `nix build`, with third-party notices"
status: submitted
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-021-release-binary
depends_on: []
scope: [flake.nix, flake.lock, Cargo.toml (profile and workspace settings only), crates/*/Cargo.toml (feature and build settings only), crates/server/build.rs (only if the Nix build needs it), THIRD-PARTY-NOTICES (new), scripts/** (a packaging or notices script and its check), docs/** (packaging and install docs), wiki/pages/development/**, wiki/pages/architecture/workspace.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, packaging; ADR-009, ADR-010, ADR-013)
---
## Must read
(set by the librarian)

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
