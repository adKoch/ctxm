#!/usr/bin/env bash
# Runs the unit tests and golden vectors of the Rust workspace, then the web UI's unit and component tests (Vitest).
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
if has_web; then
  web_test
fi
