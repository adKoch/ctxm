#!/usr/bin/env bash
# Lints the shell scripts and their bash stand-ins (shellcheck), the scripts' .mjs files and Node stand-ins (Biome
# format check and lint, tsc type check), the Rust workspace (format check, clippy with warnings as errors) and the
# web UI (Biome format check and lint, svelte-check type check, no HTML rendering of text).
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
# shellcheck source=lib/script-checks.sh
source "$REPO_ROOT/scripts/lib/script-checks.sh"
cd "$REPO_ROOT" || exit
scripts_shell_lint
if has_rust_workspace; then
  cargo fmt --all --check
  cargo clippy --workspace --all-targets -- -D warnings
fi
if has_web; then
  web_lint
  scripts_mjs_lint
fi
