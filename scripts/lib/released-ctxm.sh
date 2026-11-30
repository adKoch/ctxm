# shellcheck shell=bash
# A released ctxm, built by the flake from the release's tag in this repository (`nix build` of that revision, with
# the locks the tag holds), never a ctxm of the host's. Sourced after common.sh.
# A first build compiles for about a minute and downloads what the tag's locks pin and the store lacks (the release
# toolchain, the release's crates). Like the entry into a shell it therefore comes before the budget: a script has
#   build_released_ctxm_before_budget <version>
# between ensure_devshell and ensure_budget, and inside its budget takes the binary with
#   build_released_ctxm <version>
# which the store then answers at once. The build is linked from the cache, so a garbage collection of the store
# keeps it and a later run downloads nothing.

readonly RELEASED_DIR="$CACHE_DIR/released-ctxm"

# A script called inside another script's budget builds inside that budget: nothing here can tell the two apart.
# Usage: build_released_ctxm_before_budget <version>
build_released_ctxm_before_budget() {
  if [[ -z "${CTXM_WITHIN_BUDGET:-}" ]]; then
    build_released_ctxm "$1" >/dev/null
  fi
}

# Prints the path of that release's ctxm in the store, building it when the store lacks it, and links the build as
# .cache/released-ctxm/<version>. A tag can be moved, so the binary must say the version the tag is named for.
# Usage: build_released_ctxm <version>   (0.7.0 builds the tag v0.7.0)
build_released_ctxm() {
  local version=$1 built
  mkdir -p "$RELEASED_DIR"
  built="$(nix build --out-link "$RELEASED_DIR/$version" --print-out-paths \
    "git+file://$REPO_ROOT?ref=refs/tags/v$version#ctxm")" \
    || die "ctxm $version cannot be built from the tag v$version of this repository (nix says why, above);" \
      "fetch the tag if the checkout lacks it"
  require_version "$built/bin/ctxm" "$version"
  printf '%s/bin/ctxm\n' "$built"
}

require_version() {
  local said
  said="$("$1" --version)"
  [[ "$said" == "ctxm $2" ]] || die "the tag v$2 builds \"$said\", not ctxm $2; the tag was moved"
}
