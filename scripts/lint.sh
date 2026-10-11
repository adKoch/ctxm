#!/usr/bin/env bash
# Lints the scripts (shellcheck) and the Rust workspace (format check, clippy with warnings as errors).
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
cd "$REPO_ROOT" || exit
shellcheck -x scripts/*.sh scripts/lib/*.sh
if has_rust_workspace; then
  cargo fmt --all --check
  cargo clippy --workspace --all-targets -- -D warnings
fi
