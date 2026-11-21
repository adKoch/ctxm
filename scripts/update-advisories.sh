#!/usr/bin/env bash
# Refreshes the advisory data the dependency audit reads (docs/scripts.md, The dependency audit): moves the two
# advisory inputs of flake.lock, and no other input, to their newest commits. It is the only script that fetches
# advisory data, and the fetch counts in its time budget. It prints the day and the number of records of both sources
# before and after: no lower bound is set for them, so a sharp drop is the only sign of data that finds less.
# All or nothing, and bound to the flake.lock it read: the new lock is written to a folder of this run under
# .cache/update-advisories/ from a copy of flake.lock taken at the start, the audit shell is built from it, and only
# then does it replace flake.lock in one rename, refusing when flake.lock changed since the copy. Afterwards run
# scripts/audit.sh and commit flake.lock by itself (nix rule 3).
# It runs in the default shell: it must work when the data pinned now can no longer be fetched or built.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/advisories.sh
source "$REPO_ROOT/scripts/lib/advisories.sh"

readonly REFRESHES_DIR="$CACHE_DIR/update-advisories"
readonly LOCK="$REPO_ROOT/flake.lock"
readonly ADVISORY_INPUTS=(advisories-rustsec advisories-github)
WORK_DIR=""
SHOWN_WORK_DIR=""
STAGED_LOCK=""
FINISHED=""

main() {
  prepare_work_dir
  trap clean_up EXIT
  describe_pinned_data
  write_new_lock
  if cmp -s "$WORK_DIR/new.lock" "$WORK_DIR/read.lock"; then
    FINISHED=1
    printf 'the advisory data is already the newest; flake.lock is unchanged\n'
    return
  fi
  describe_new_data
  replace_lock
  FINISHED=1
  printf 'flake.lock pins the new data; run scripts/audit.sh, then commit flake.lock by itself\n'
}

# A folder of this run, so two refreshes never share one (nix rule 8), with the copy of flake.lock everything after
# is based on.
prepare_work_dir() {
  mkdir -p "$REFRESHES_DIR"
  WORK_DIR="$(mktemp -d "$REFRESHES_DIR/run.XXXXXX")"
  SHOWN_WORK_DIR="${WORK_DIR#"$REPO_ROOT"/}"
  cp "$LOCK" "$WORK_DIR/read.lock"
}

# The data pinned now is counted only when it is in the store: it is not fetched again for a count.
describe_pinned_data() {
  if ! print_flake_advisories --offline --reference-lock-file "$WORK_DIR/read.lock" \
    >"$WORK_DIR/before" 2>"$WORK_DIR/before.log"; then
    printf 'before: the data pinned now is not in the store, so it is not counted (%s/before.log)\n' "$SHOWN_WORK_DIR"
  elif ! print_counts before; then
    printf 'before: the data pinned now cannot be counted (%s/before.log)\n' "$SHOWN_WORK_DIR"
  fi
}

# Writes the lock with only the advisory inputs moved; nix writes nothing when they are already the newest.
write_new_lock() {
  cp "$WORK_DIR/read.lock" "$WORK_DIR/new.lock"
  nix flake update "${ADVISORY_INPUTS[@]}" --flake "$REPO_ROOT" \
    --reference-lock-file "$WORK_DIR/read.lock" --output-lock-file "$WORK_DIR/new.lock"
}

# Without the counts nothing would show data that finds less, so a refresh that cannot count installs nothing.
describe_new_data() {
  print_flake_advisories --reference-lock-file "$WORK_DIR/new.lock" >"$WORK_DIR/after" 2>"$WORK_DIR/after.log" \
    || die "the audit shell cannot be built from the new data ($SHOWN_WORK_DIR/after.log); flake.lock is unchanged"
  print_counts after \
    || die "the new data cannot be counted ($SHOWN_WORK_DIR/after.log); flake.lock is unchanged; report the log"
}

# Prints the day and the number of records of both sources from the values print_flake_advisories wrote, or fails
# with the reason in <label>.log.
print_counts() {
  local label=$1 values crates npm
  mapfile -t values <"$WORK_DIR/$label"
  crates="$(count_rustsec_advisories "${values[0]}" 2>>"$WORK_DIR/$label.log")" || return 1
  npm="$(node "$REPO_ROOT/scripts/audit/zip-records.mjs" "${values[2]}/osv-scanner/npm/all.zip" \
    2>>"$WORK_DIR/$label.log")" || return 1
  printf '%-7s crates %s, %s advisories (RustSec); npm %s, %s records (GitHub)\n' \
    "$label:" "${values[1]}" "$crates" "${values[3]}" "$npm"
}

# The advisories cargo-audit loads: one Markdown file each, for crates and for Rust itself.
count_rustsec_advisories() {
  find "$1/crates" "$1/rust" -type f -name '*.md' | wc -l
}

# Stages the new lock next to flake.lock and renames it over flake.lock in one step, so an interrupted refresh leaves
# the old one whole. A flake.lock that changed since it was read (a checkout, a merge) is left as it is.
replace_lock() {
  STAGED_LOCK="$(mktemp "$REPO_ROOT/.flake.lock.XXXXXX")"
  cp "$WORK_DIR/new.lock" "$STAGED_LOCK"
  chmod --reference="$LOCK" "$STAGED_LOCK"
  cmp -s "$WORK_DIR/read.lock" "$LOCK" \
    || die "flake.lock changed while the refresh ran; it is left as it is now; run $(shown_script_path) again"
  mv -f "$STAGED_LOCK" "$LOCK"
  STAGED_LOCK=""
}

# A staged lock never stays behind; the run's folder stays only when the refresh failed, for the log its line names.
clean_up() {
  if [[ -n "$STAGED_LOCK" ]]; then
    rm -f "$STAGED_LOCK"
  fi
  if [[ -n "$FINISHED" ]]; then
    rm -rf "$WORK_DIR"
  fi
}

main "$@"
