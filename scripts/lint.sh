#!/usr/bin/env bash
# Lints the scripts (shellcheck), the Rust workspace (format check, clippy with warnings as errors) and the web UI
# (Biome format check and lint, svelte-check type check, no HTML rendering of text).
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
cd "$REPO_ROOT" || exit
shellcheck -x scripts/*.sh scripts/lib/*.sh
if has_rust_workspace; then
  cargo fmt --all --check
  cargo clippy --workspace --all-targets -- -D warnings
fi
if has_web; then
  web_lint
fi
