#!/usr/bin/env bash
# Fails when the default dev shell or the release (ctxm and its source archive) would pull what belongs in the audit
# or browser shell (REQ-012; wiki/pages/architecture/toolchain/shells.md): their packages by store name, or an advisory
# input of flake.lock, on any system; when a named shell's CTXM_SHELL is not its own name, or its CTXM_FLAKE_HASH is
# not what print_flake_hash gives (ensure_named_shell); and when CTXM_SCRIPT, CTXM_SETPRIV or CTXM_CHROMIUM, read
# from the default and browser shells, is not a store path of its program. From a plain shell it first enters the
# tree's default shell (ensure_devshell), as every script does.
# Every advisory input of flake.lock is replaced by a stand-in folder while evaluating, with two sets: `first` and
# `second` (other content and another date). A checked output whose derivation differs between them uses an input
# (its path, hash or date), a read of an advisory file while evaluating
# fails, and a checked closure holding an input at the path the lock records fails too: that is a fetch by the flake's
# own code (`builtins.fetchTree`), which no stand-in replaces and which fetches while evaluating, before the check
# refuses it. Not seen: a use that changes no derivation (an input only forced, a `pathExists` with the same answer on
# all sets), and a fetch of its own that is not at the locked path (another revision) or only read while evaluating.
# Short of such a fetch it fetches and builds nothing, also on a tree that breaks the rule; the store gets the
# stand-ins and derivations.
# Controls keep it from going blind: the audit shell must show every stand-in and its packages and differ between the
# sets, the browser shell must show its package, every named shell must have both its name and its hash judged, and
# the host's Nix must date each stand-in from its files, as its flake metadata says: a host Nix that does not would
# give both sets one date and hide a read of an input's date alone. Nothing in the flake reads such a date now (the
# audit prints the newest advisory's own), so the control asks Nix, not the audit shell. The audit shell's
# CTXM_CARGO_AUDIT and CTXM_OSV_SCANNER are store paths of their programs too. On success it prints each checked
# derivation: equal output before and after a flake change means none of them changed.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/default-shell-evaluate.sh
source "$REPO_ROOT/scripts/lib/default-shell-evaluate.sh"
# shellcheck source=lib/default-shell-closures.sh
source "$REPO_ROOT/scripts/lib/default-shell-closures.sh"

readonly WORK_DIR="$CACHE_DIR/check-default-shell"
readonly STAND_INS="$WORK_DIR/stand-ins"
readonly NIX_LOG="$WORK_DIR/nix.log"
readonly CLOSURE="$WORK_DIR/closure"
problems=0
# The stand-ins' content and their dates, in seconds since 1970.
readonly FIRST_CONTENT=first SECOND_CONTENT=second
readonly FIRST_DATE=86400 SECOND_DATE=172800

main() {
  mkdir -p "$WORK_DIR"
  rm -rf "$STAND_INS"
  list_advisory_inputs >"$WORK_DIR/inputs"
  make_stand_ins first "$FIRST_CONTENT" "$FIRST_DATE"
  make_stand_ins second "$SECOND_CONTENT" "$SECOND_DATE"
  list_each_set
  require_dates_seen
  write_stand_in_paths first
  require_stand_ins_placed
  write_locked_paths
  list_changed_outputs >"$WORK_DIR/changed"
  require_named_shells_judged "$WORK_DIR/derivations-first"
  check_each_derivation <"$WORK_DIR/derivations-first"
  ((problems == 0)) || die "$problems output(s) pull the audit's or the browser's downloads; keep them in their shells"
}

list_each_set() {
  local set
  for set in first second; do
    list_derivations "$set" >"$WORK_DIR/derivations-$set"
  done
}

# The sets differ in the inputs' dates only when the host's Nix reads a stand-in's date from its files.
require_dates_seen() {
  list_stand_in_dates first >"$WORK_DIR/dates-first"
  list_stand_in_dates second >"$WORK_DIR/dates-second"
  require_stand_ins_dated first "$FIRST_DATE"
  require_stand_ins_dated second "$SECOND_DATE"
}

list_changed_outputs() {
  compare_stand_in_sets second "this check no longer sees the inputs' use"
}

main "$@"
