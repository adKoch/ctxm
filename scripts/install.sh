#!/usr/bin/env bash
# Builds the release ctxm (`nix build .#ctxm`: the static binary with the web UI, ADR-009) and puts it in a bin
# folder, replacing an older ctxm there. Writes nothing outside that folder and creates it only after a successful
# build; edits no shell profile.
# Usage: scripts/install.sh [folder]   (default: ~/.local/bin; docs/packaging.md); --help / -h prints the usage.
# Needs only nix: `nix build` brings the whole toolchain, so the script does not enter the dev shell.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"

usage() {
  printf 'usage: scripts/install.sh [folder]\n'
  printf '  builds ctxm with nix build and puts it in the folder (default: ~/.local/bin), replacing an older ctxm\n'
  printf '  -h, --help  prints this usage and changes nothing\n'
  printf '  a folder whose name starts with - is given as ./-name\n'
}

# Help and options come before any build or write: an argument starting with - is never taken as the folder.
case "${1:-}" in
  -h | --help)
    usage
    exit 0
    ;;
  -*)
    usage >&2
    die "unknown option: $1"
    ;;
esac

TARGET_DIR="${1:-$HOME/.local/bin}"
STAGED=""

cleanup() {
  if [[ -n "$STAGED" ]]; then
    rm -f "$STAGED"
  fi
}
trap cleanup EXIT

# Prints the store path of the built ctxm; fails (and so the script, before any write) when the build fails.
build_release() {
  command -v nix >/dev/null || die "nix not found; install Nix with flakes enabled (docs/setup.md)"
  printf 'building ctxm with nix build (about a minute the first time)...\n' >&2
  nix build --no-link --print-out-paths "$REPO_ROOT#ctxm" | tail -n 1
}

# Says which ctxm the folder holds now, if any.
describe_previous() {
  local installed="$TARGET_DIR/ctxm"
  if [[ -x "$installed" ]]; then
    printf 'replacing %s (%s)\n' "$installed" "$("$installed" --version 2>/dev/null || printf 'version unknown')"
  fi
}

# Copies the binary next to its final name, checks that it runs, then renames it over the old one in one step.
place_binary() {
  local built="$1"
  STAGED="$(mktemp "$TARGET_DIR/.ctxm.install.XXXXXX")"
  install -m 755 "$built/bin/ctxm" "$STAGED"
  "$STAGED" --version >/dev/null || die "the built ctxm does not run; $TARGET_DIR/ctxm is unchanged"
  mv -f "$STAGED" "$TARGET_DIR/ctxm"
  STAGED=""
}

# Says where ctxm went, which ctxm runs by name, and where its notices are.
report() {
  printf 'installed %s: %s\n' "$("$TARGET_DIR/ctxm" --version)" "$TARGET_DIR/ctxm"
  report_path
  printf 'its license and third-party notices: LICENSE and THIRD-PARTY-NOTICES in %s\n' "$REPO_ROOT"
}

# Says whether the folder is on PATH and, when another ctxm comes first on PATH, that it is the one that runs.
report_path() {
  local runner
  runner="$(type -P ctxm || true)"
  if [[ -n "$runner" ]] && ! is_installed_ctxm "$runner"; then
    report_other_ctxm "$runner"
  elif target_on_path; then
    printf '%s is on your PATH: run ctxm from any folder\n' "$TARGET_DIR"
  elif [[ -n "$runner" ]]; then
    printf '%s leads to the installed ctxm: run ctxm from any folder\n' "$runner"
  else
    printf '%s is not on your PATH: add it to PATH to run ctxm by name\n' "$TARGET_DIR"
  fi
}

# `-ef` compares the files the paths lead to, so a link to the installed ctxm (in any folder) is not another ctxm.
is_installed_ctxm() {
  [[ "$1" -ef "$TARGET_DIR/ctxm" ]]
}

# Names the other ctxm that runs by name and how to make the installed one run instead.
report_other_ctxm() {
  local other="$1"
  if target_on_path; then
    printf '%s is on your PATH, but %s (%s) comes earlier and runs first: remove it or put %s before it\n' \
      "$TARGET_DIR" "$other" "$(version_of "$other")" "$TARGET_DIR"
  else
    printf '%s is not on your PATH, and %s (%s) runs as ctxm: add the folder to PATH before it\n' \
      "$TARGET_DIR" "$other" "$(version_of "$other")"
  fi
}

# Compares resolved folders, so a PATH entry written differently (a link, a trailing slash) still counts.
target_on_path() {
  local entry entries
  IFS=':' read -ra entries <<<"$PATH"
  for entry in "${entries[@]}"; do
    [[ "$(physical_dir "${entry:-.}")" == "$TARGET_DIR" ]] && return 0
  done
  return 1
}

version_of() {
  "$1" --version 2>/dev/null || printf 'version unknown'
}

# Prints the folder's path with links resolved; prints nothing when it is not an existing folder.
physical_dir() {
  (cd "$1" 2>/dev/null && pwd -P) || true
}

# Resolves the folder in place: comparing it with PATH entries and with `type -P` needs the resolved form.
resolve_target() {
  local resolved
  resolved="$(physical_dir "$TARGET_DIR")"
  [[ -n "$resolved" ]] || die "cannot use $TARGET_DIR as the folder"
  TARGET_DIR="$resolved"
}

# An existing folder is resolved before the build (a wrong one fails early); a missing one is created only after it.
[[ "$TARGET_DIR" == /* ]] || TARGET_DIR="$PWD/$TARGET_DIR"
if [[ -e "$TARGET_DIR" ]]; then
  resolve_target
fi
built="$(build_release)" || die "nix build failed; $TARGET_DIR/ctxm is unchanged"
mkdir -p "$TARGET_DIR" || die "cannot create $TARGET_DIR"
resolve_target
describe_previous
place_binary "$built"
report
