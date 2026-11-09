#!/usr/bin/env bash
# Builds the release ctxm (`nix build .#ctxm`: the static binary with the web UI, ADR-009) and puts it in a bin
# folder, replacing an older ctxm there. Writes nothing outside that folder; edits no shell profile.
# Usage: scripts/install.sh [folder]   (default: ~/.local/bin; docs/packaging.md)
# Needs only nix: `nix build` brings the whole toolchain, so the script does not enter the dev shell.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"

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
  mkdir -p "$TARGET_DIR"
  STAGED="$(mktemp "$TARGET_DIR/.ctxm.install.XXXXXX")"
  install -m 755 "$built/bin/ctxm" "$STAGED"
  "$STAGED" --version >/dev/null || die "the built ctxm does not run; $TARGET_DIR/ctxm is unchanged"
  mv -f "$STAGED" "$TARGET_DIR/ctxm"
  STAGED=""
}

# Says where ctxm went, whether the folder is on PATH, and where its notices are.
report() {
  printf 'installed %s: %s\n' "$("$TARGET_DIR/ctxm" --version)" "$TARGET_DIR/ctxm"
  if [[ ":$PATH:" == *":$TARGET_DIR:"* ]]; then
    printf '%s is on your PATH: run ctxm from any folder\n' "$TARGET_DIR"
  else
    printf '%s is not on your PATH: add it to PATH to run ctxm by name\n' "$TARGET_DIR"
  fi
  printf 'its license and third-party notices: LICENSE and THIRD-PARTY-NOTICES in %s\n' "$REPO_ROOT"
}

TARGET_DIR="$(mkdir -p "$TARGET_DIR" && cd "$TARGET_DIR" && pwd)" || die "cannot use $TARGET_DIR as the folder"
built="$(build_release)" || die "nix build failed; $TARGET_DIR/ctxm is unchanged"
describe_previous
place_binary "$built"
report
