# shellcheck shell=bash
# A released ctxm, built by the flake from the release's tag in this repository (`nix build` of that revision, with
# the locks the tag holds), never a ctxm of the host's. Sourced after common.sh. It is a file of its own, though one
# probe uses it, because its build is called before that script's budget is taken, so before the script's own
# functions could be read.
# A first build compiles for about a minute and downloads what the tag's locks pin and the store lacks (the release
# toolchain, the release's crates). Like the entry into a shell it therefore comes before the budget: a script has
#   build_released_ctxm_before_budget <version>
# between ensure_devshell and ensure_budget. Inside its budget it builds again, which the store then answers at once,
# and takes the binary:
#   build_released_ctxm <version>
#   released_ctxm <version>
# The build is linked from the cache, so a garbage collection of the store keeps the binary. The link does not keep
# what the evaluation of the tag reads (its locked inputs), which a build after a garbage collection may download.

readonly RELEASED_DIR="$CACHE_DIR/released-ctxm"

# A script called inside another script's budget builds inside that budget: nothing here can tell the two apart.
# Usage: build_released_ctxm_before_budget <version>
build_released_ctxm_before_budget() {
  if [[ -z "${CTXM_WITHIN_BUDGET:-}" ]]; then
    build_released_ctxm "$1"
  fi
}

# Builds that release's ctxm when the store lacks it, and links the build as .cache/released-ctxm/<version>.
# Usage: build_released_ctxm <version>   (0.7.0 builds the tag v0.7.0)
build_released_ctxm() {
  mkdir -p "$RELEASED_DIR"
  nix build --out-link "$RELEASED_DIR/$1" "git+file://$REPO_ROOT?ref=refs/tags/v$1#ctxm" \
    || die "ctxm $1 cannot be built from the tag v$1 of this repository (nix says why, above);" \
      "fetch the tag if the checkout lacks it"
}

# Prints the path of the ctxm build_released_ctxm linked. A tag can be moved, so the binary must say the version the
# tag is named for; it is asked with no variable of the caller's.
# Usage: released_ctxm <version>
released_ctxm() {
  local binary="$RELEASED_DIR/$1/bin/ctxm" said
  said="$(env --ignore-environment "$binary" --version)"
  [[ "$said" == "ctxm $1" ]] || die "the tag v$1 builds \"$said\", not ctxm $1; the tag was moved"
  printf '%s\n' "$binary"
}
