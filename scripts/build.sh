#!/usr/bin/env bash
# Builds the Rust workspace. Usage: scripts/build.sh [cargo build args]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
skip_without_rust
cd "$REPO_ROOT" || exit
cargo build --workspace --all-targets "$@"
