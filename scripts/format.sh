#!/usr/bin/env bash
# Formats the Rust workspace, the web UI and the scripts' .mjs files with their Node stand-ins (Biome) in place.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
# shellcheck source=lib/script-checks.sh
source "$REPO_ROOT/scripts/lib/script-checks.sh"
if has_rust_workspace; then
  (cd "$REPO_ROOT" && cargo fmt --all)
fi
if has_web; then
  web_format
  scripts_mjs_format
fi
