#!/usr/bin/env bash
# Compares the e2e library's project locked by 0.7 (tests/e2e/src/legacy_sandbox.rs, which keeps 0.7's lock and
# registry as text) with what the released ctxm 0.7.0 leaves after `apply coding` and `apply nix` in a project
# holding the user's coding.md, byte for byte: every file of the home, the project and the registry among them.
# A probe, not a check: run it before and after changing a text of that fixture.
# ctxm 0.7.0 is built by the flake from the tag v0.7.0 of this repository (scripts/lib/released-ctxm.sh); no ctxm or
# git of the host's is called. It runs where the fixture's home stood, so the registry, which names the project's
# path, is compared as it is.
# Usage: scripts/probe-0.7-project.sh   (docs/scripts.md, Probe tools)
# Everything it writes is under .cache/probe-0.7-project/: the build of the fixture's crate, and a folder per run,
# kept only when the two differ.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
# shellcheck source=lib/released-ctxm.sh
source "$REPO_ROOT/scripts/lib/released-ctxm.sh"
readonly RELEASE=0.7.0
build_released_ctxm_before_budget "$RELEASE"
ensure_budget "$@"
# shellcheck source=lib/probe-runs.sh
source "$REPO_ROOT/scripts/lib/probe-runs.sh"

readonly FIXTURE_CRATE_SOURCE="$REPO_ROOT/scripts/probe-0.7-project"
readonly FIXTURE_CRATE="$CACHE_DIR/probe-0.7-project/fixture-crate"
readonly TEMPLATES=(coding nix)
# Where the fixture built its home, and where 0.7.0 then builds its own; the fixture's library.
HOME_PLACE=""
LIBRARY=""
# The two homes compared, in the run's folder: each is moved there once it is whole.
readonly KEPT=kept-by-the-fixture
readonly LEFT="left-by-$RELEASE"

main() {
  local released
  released="$(build_released_ctxm "$RELEASE")"
  remove_run_folder_at_exit
  make_run_folder
  build_fixture_crate
  write_fixture
  set_aside "$KEPT"
  apply_templates_with "$released"
  set_aside "$LEFT"
  report_comparison
}

# Cargo writes a crate's lock beside it, so the crate is built as a copy in the cache, with the workspace's lock:
# the same crates at the same versions, none fetched.
build_fixture_crate() {
  mkdir -p "$FIXTURE_CRATE"
  cp "$FIXTURE_CRATE_SOURCE/Cargo.toml" "$FIXTURE_CRATE_SOURCE/main.rs" "$REPO_ROOT/Cargo.lock" "$FIXTURE_CRATE/"
  CARGO_TARGET_DIR="$FIXTURE_CRATE/target" cargo build --offline --quiet --manifest-path "$FIXTURE_CRATE/Cargo.toml"
}

# The fixture builds its home and its library in the temporary folder, here one of the run's. Sets HOME_PLACE and
# LIBRARY, and leaves the user's coding.md from before 0.7 in the run's folder.
write_fixture() {
  local places
  mkdir "$RUN_DIR/built"
  places="$(TMPDIR="$RUN_DIR/built" "$FIXTURE_CRATE/target/debug/fixture-on-disk" "$RUN_DIR/own-coding.md")"
  {
    IFS= read -r HOME_PLACE
    IFS= read -r LIBRARY
  } <<<"$places"
}

# Moves the home out of its place, into the run's folder under that name; the place is free for the next home.
# Usage: set_aside <name>
set_aside() {
  mv "$HOME_PLACE" "$RUN_DIR/$1"
}

# The project as the user had it, then each template applied by that ctxm, answering its question with yes.
# Usage: apply_templates_with <ctxm>
apply_templates_with() {
  local template
  mkdir -p "$HOME_PLACE/project"
  cp "$RUN_DIR/own-coding.md" "$HOME_PLACE/project/coding.md"
  for template in "${TEMPLATES[@]}"; do
    apply_alone "$1" "$template" || refuse_failed_apply "$template"
  done
}

# Nothing of the caller's environment reaches that ctxm: its home is the run's, its library the fixture's.
# Usage: apply_alone <ctxm> <template>
apply_alone() {
  (cd "$HOME_PLACE" && env -i HOME="$HOME_PLACE" CTXM_LIBRARY="$LIBRARY" "$1" -C "$HOME_PLACE/project" \
    apply "$2" <<<y) >"$RUN_DIR/apply-$2.log" 2>&1
}

refuse_failed_apply() {
  KEEP_RUN_DIR=1
  die "ctxm $RELEASE did not apply $1 ($SHOWN_RUN_DIR/apply-$1.log); nothing was compared"
}

# diff answers 1 for a difference and 2 when it could not read a side; neither is "identical". It names the files
# from the run's folder.
report_comparison() {
  if (cd "$RUN_DIR" && diff --recursive --no-dereference "$KEPT" "$LEFT") >"$RUN_DIR/differences" 2>&1; then
    report_identical
  else
    report_different
  fi
}

report_identical() {
  (cd "$RUN_DIR/$KEPT" && find . -type f -printf 'identical: %P\n' | LC_ALL=C sort)
  printf 'legacy_sandbox::locked_by_0_7() is what ctxm %s leaves: every file above is the same, byte for byte\n' \
    "$RELEASE"
}

report_different() {
  KEEP_RUN_DIR=1
  cat "$RUN_DIR/differences"
  die "legacy_sandbox::locked_by_0_7() is not what ctxm $RELEASE leaves (above, the fixture's side first);" \
    "both homes are kept in $SHOWN_RUN_DIR/"
}

main "$@"
