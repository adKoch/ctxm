#!/usr/bin/env bash
# Formats the Rust workspace in place.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
skip_without_rust
cd "$REPO_ROOT" || exit
cargo fmt --all
