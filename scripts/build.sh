#!/usr/bin/env bash
# Builds the web UI into web/dist/ (first, so the server can serve it), then the Rust workspace.
# Usage: scripts/build.sh [cargo build args]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
if has_web; then
  web_build
fi
skip_without_rust
cd "$REPO_ROOT" || exit
cargo build --workspace --all-targets "$@"
