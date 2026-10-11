# shellcheck shell=bash
# Shared helpers for scripts/. Every script starts with:
#   source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
#   ensure_devshell "$@"

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CACHE_DIR="$REPO_ROOT/.cache"
export REPO_ROOT CACHE_DIR

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

# Re-runs the calling script inside the pinned Nix dev shell unless already there,
# so every script works the same from a plain host shell and from `nix develop`.
ensure_devshell() {
  if [[ "${CTXM_DEVSHELL:-}" == "1" ]]; then
    return
  fi
  command -v nix >/dev/null || die "nix not found; install Nix with flakes enabled (docs/setup.md)"
  local script
  script="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
  exec nix develop "$REPO_ROOT" --command "$script" "$@"
}

# The Rust workspace appears with the first code task; until then Rust steps are skipped.
has_rust_workspace() {
  [[ -f "$REPO_ROOT/Cargo.toml" ]]
}

skip_without_rust() {
  if ! has_rust_workspace; then
    printf 'skip: no Cargo.toml yet\n'
    exit 0
  fi
}
