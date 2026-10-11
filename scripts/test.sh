#!/usr/bin/env bash
# Runs the unit tests and golden vectors of the Rust workspace. Usage: scripts/test.sh [cargo test args]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
skip_without_rust
cd "$REPO_ROOT" || exit
cargo test --workspace "$@"
