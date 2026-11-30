# shellcheck shell=bash
# Shared helpers for scripts/. Every script starts with:
#   source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
#   ensure_devshell "$@"
#   ensure_budget "$@"
# Two do not take the last line: check.sh gives each of its steps a budget itself, and install.sh runs outside the
# dev shell. A script that needs another of the flake's shells has `ensure_named_shell <name> "$@"` in place of the
# second line, so the shell is entered before the budget is taken. A script that needs a released ctxm built has
# `build_released_ctxm_before_budget <version>` (lib/released-ctxm.sh) between the second and the last line; called
# inside another script's budget, that build runs inside it.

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
    forget_shell_entry default
    return
  fi
  enter_flake_shell default "$@"
}

# Re-runs the calling script inside the flake's shell of that name (`audit`, `browser`) unless already there and
# current. Two variables decide it: CTXM_SHELL, which each of those shells sets to its own name, and CTXM_FLAKE_HASH,
# the hash of the flake's files it was built from. A shell entered before the flake changed carries another hash, and
# is entered again. A value a shell exports (CTXM_CHROMIUM, the advisory paths) is never taken for it, so one exported
# on the host does not stand in for the shell. Every such shell sets CTXM_DEVSHELL=1, so ensure_devshell would stop
# in whichever shell the caller is in. The default shell sets no CTXM_SHELL: it is ensure_devshell's.
ensure_named_shell() {
  local name=$1
  shift
  if [[ "$name" == default ]]; then
    die "$(shown_script_path) asks ensure_named_shell for the default shell; use ensure_devshell for it"
  fi
  if shell_is_current "$name"; then
    forget_shell_entry "$name"
    return
  fi
  enter_flake_shell "$name" "$@"
}

# True when the shell says it is that one and was built from the flake's files as they are now.
shell_is_current() {
  [[ "${CTXM_SHELL:-}" == "$1" && "${CTXM_FLAKE_HASH:-}" == "$(print_flake_hash)" ]]
}

# Prints the hash nix/named-shells.nix sets as CTXM_FLAKE_HASH: the sha256 of each of flake.nix, flake.lock and
# nix/*.nix, joined, then hashed. The nix/ files are the ones Nix's readDir lists, dotfiles too, sorted by bytes as
# Nix sorts them, whatever the caller's locale. Nix sees tracked files only, so a new nix/ file not yet added to git
# is read here and not there. The subshell keeps the glob's option inside this function.
print_flake_hash() (
  local LC_ALL=C file
  shopt -s dotglob
  for file in "$REPO_ROOT/flake.nix" "$REPO_ROOT/flake.lock" "$REPO_ROOT"/nix/*.nix; do
    sha256sum <"$file" | cut -d' ' -f1
  done | tr -d '\n' | sha256sum | cut -d' ' -f1
)

# Clears the mark of the entry into that shell, and no other shell's: a script that asks for two shells keeps the
# mark of the one that does not say its name, and is refused there instead of entering it again without end.
forget_shell_entry() {
  if [[ "${CTXM_ENTERED_SHELL:-}" == "$1" ]]; then
    unset CTXM_ENTERED_SHELL
  fi
}

# Entering a shell may download (a first entry, or one after a garbage collection), so it happens before a budget is
# taken and never inside one. CTXM_ENTERED_SHELL marks the entry, so a shell that does not say it was entered is
# refused instead of entered again without end.
enter_flake_shell() {
  local name=$1
  shift
  refuse_shell_entry "$name"
  export CTXM_ENTERED_SHELL=$name
  exec nix develop "$REPO_ROOT#$name" --command "$(script_path)" "$@"
}

refuse_shell_entry() {
  if [[ "${CTXM_ENTERED_SHELL:-}" == "$1" && "${CTXM_SHELL:-}" == "$1" ]]; then
    die "the $1 shell was entered but was built from other flake files than the ones now; git add any new nix/ file," \
      "or unset CTXM_ENTERED_SHELL if it was set outside the scripts"
  fi
  if [[ "${CTXM_ENTERED_SHELL:-}" == "$1" ]]; then
    die "the $1 shell was entered but does not say so; $(print_shell_mark_advice "$1")," \
      "or unset CTXM_ENTERED_SHELL if it was set outside the scripts"
  fi
  if [[ -n "${CTXM_WITHIN_BUDGET:-}" ]]; then
    die "$(shown_script_path) cannot enter the $1 shell inside another script's budget; run it by itself"
  fi
  command -v nix >/dev/null || die "nix not found; install Nix with flakes enabled (docs/setup.md)"
}

# What a shell says it was entered with: the default shell CTXM_DEVSHELL, every other its name in CTXM_SHELL.
print_shell_mark_advice() {
  if [[ "$1" == default ]]; then
    printf 'set CTXM_DEVSHELL=1 in nix/default-shell.nix'
  else
    printf 'set CTXM_SHELL to its name in nix/named-shells.nix'
  fi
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
