# shellcheck shell=bash
# Shared helpers for scripts/. Every script starts with:
#   source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
#   ensure_devshell "$@"
#   ensure_budget "$@"
# Two do not take the last line: check.sh gives each of its steps a budget itself, and install.sh runs outside the
# dev shell.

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
  exec nix develop "$REPO_ROOT" --command "$(script_path)" "$@"
}

# Prints the calling script's absolute path, for running it again.
script_path() {
  printf '%s/%s\n' "$(cd "$(dirname "$0")" && pwd)" "$(basename "$0")"
}

# Prints the calling script's path for a message: from the repository root when it is inside, otherwise absolute.
shown_script_path() {
  local path
  path="$(script_path)"
  printf '%s\n' "${path#"$REPO_ROOT"/}"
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

# shellcheck source=budget.sh
source "$REPO_ROOT/scripts/lib/budget.sh"
