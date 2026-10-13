# Test plan 0.1 (main 2beaa0d)

Ordered by risk. Checkpoint after each step.

1. `scripts/check.sh` (build, lint, 1051 tests: unit, golden vectors, 40+ e2e files, web Vitest, wiki, API, notices). ~2 min.
2. Packaged binary: `nix build`, then `tests/e2e/release/journey.sh <result>/bin/ctxm` (config, init, apply with review, TOML
   key-merge, executable bit, clean and conflicting update, resolve, unapply, take-original, serve token and API).
3. Browser: `m4-setup.sh` + `m4-hostile-setup.sh` into a fresh root, `m4-browser.mjs` against the packaged binary (library,
   compose, projects, status, diff, incoming, merge view resolve, plan-changed, hostile names, CSP violations);
   `csp-probe.mjs` for the page alone.
4. Scope review: no test deleted (same-named tests in different files test different commands; the 16 s in `cli.rs` is the
   one-off `cargo build` of the binary, not the test).
