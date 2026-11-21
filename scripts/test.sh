#!/usr/bin/env bash
# Runs the unit tests and golden vectors of the Rust workspace, the tests of the scripts' Node modules (node --test),
# then the web UI's unit and component tests (Vitest).
# Usage: scripts/test.sh [cargo test args]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
if has_rust_workspace; then
  (cd "$REPO_ROOT" && cargo test --workspace "$@")
else
  printf 'skip: no Cargo.toml yet\n'
fi
# The pattern is quoted: node expands it, so a new tests folder under scripts/ needs no change here.
(cd "$REPO_ROOT" && node --test 'scripts/**/tests/*.test.mjs')
if has_web; then
  web_test
fi
