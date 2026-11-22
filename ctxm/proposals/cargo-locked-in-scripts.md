# Proposal: cargo --locked in build, test and lint scripts
From: inspector, task REQ-012-1N-manifest-floors round 1 (2026-11-22). For the owner (changes how the scripts behave).

Proposed: have `scripts/build.sh`, `scripts/test.sh` and `scripts/lint.sh` pass `--locked` to cargo. Today they call `cargo build` / `cargo test` / `cargo clippy` without it, so a lock below a floor is quietly re-resolved and `Cargo.lock` rewritten in place. The refusal the milestone promises exists only where `--locked` or `--frozen` is passed (the Nix build, `cargo about --frozen`).
