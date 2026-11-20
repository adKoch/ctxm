#!/usr/bin/env bash
# Formats the Rust workspace and the web UI (Biome) in place.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
if has_rust_workspace; then
  (cd "$REPO_ROOT" && cargo fmt --all)
fi
if has_web; then
  web_format
fi
