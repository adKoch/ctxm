#!/usr/bin/env bash
# Refreshes the advisory data the dependency audit reads (docs/scripts.md, The dependency audit): moves the two
# advisory inputs of flake.lock, and no other input, to their newest commits. It is the only script that fetches
# advisory data, and the fetch counts in its time budget. It prints the newest advisory's date and the number of
# records of both sources before and after: no lower bound is set for them, so a sharp drop is the only sign of data
# that finds less than before.
# All or nothing, and bound to the flake.lock it read: the new lock is written to a folder of this run under
# .cache/update-advisories/ from a copy of flake.lock taken at the start, the audit shell is built from it, the
# audit's controls must pass on its data with its tools, and only then does it replace flake.lock in one rename,
# refusing when flake.lock changed since the copy. Nix answers from its cache when it cannot reach GitHub, so the
# newest commits are asked of the upstream first (scripts/lib/advisories-upstream.sh) and a new lock that does not
# pin them is refused: a refresh that did not reach the upstream reports no data and installs nothing. Afterwards run
# scripts/audit.sh and commit flake.lock by itself (nix rule 3), unless the new data brings a finding: an accepted
# entry for it lands in the same commit, and an upgrade that clears it is committed first, by itself
# (wiki/pages/security/audit/accepted-advisories/adding.md).
# It runs in the default shell: it must work when the data pinned now can no longer be fetched or built.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/advisories.sh
source "$REPO_ROOT/scripts/lib/advisories.sh"
# shellcheck source=lib/advisories-scan.sh
source "$REPO_ROOT/scripts/lib/advisories-scan.sh"
# shellcheck source=lib/advisories-upstream.sh
source "$REPO_ROOT/scripts/lib/advisories-upstream.sh"

readonly REFRESHES_DIR="$CACHE_DIR/update-advisories"
readonly LOCK="$REPO_ROOT/flake.lock"
readonly ADVISORY_INPUTS=(advisories-rustsec advisories-github)
WORK_DIR=""
SHOWN_WORK_DIR=""
FINISHED=""
KEEP_WORK_DIR=""

main() {
  prepare_work_dir
  trap clean_up EXIT
  describe_pinned_data
  read_upstream_heads
  write_new_lock
  require_upstream_heads
  if new_lock_moves_nothing; then
    printf 'the advisory data is already the newest; flake.lock is unchanged\n'
  else
    install_new_data
  fi
  FINISHED=1
}

new_lock_moves_nothing() {
  cmp -s "$WORK_DIR/new.lock" "$WORK_DIR/read.lock"
}

install_new_data() {
  describe_new_data
  require_controls_on_new_data
  replace_lock
  printf 'flake.lock pins the new data; run scripts/audit.sh, then commit flake.lock by itself\n'
  printf 'a new finding: commit its accepted entry with flake.lock, or its upgrade first (docs/scripts.md)\n'
}

# A folder of this run, so two refreshes never share one (nix rule 8). What would stop the refresh at its end, or
# open its question to the upstreams, is refused here, before anything is asked or downloaded. Then the folder gets
# the copy of flake.lock everything after is based on, and the folders git and the audit's tools run in.
prepare_work_dir() {
  mkdir -p "$REFRESHES_DIR"
  remove_stale_runs "$REFRESHES_DIR"
  WORK_DIR="$(mktemp -d "$REFRESHES_DIR/run.XXXXXX")"
  SHOWN_WORK_DIR="${WORK_DIR#"$REPO_ROOT"/}"
  require_lock_replaceable_in_one_step
  require_ceiling_nameable
  cp "$LOCK" "$WORK_DIR/read.lock"
  mkdir -p "$WORK_DIR/git/home"
  prepare_tool_folders
}

# replace_lock renames the new lock over flake.lock, which is one step only within one file system.
require_lock_replaceable_in_one_step() {
  [[ "$(stat -c %d "$WORK_DIR")" == "$(stat -c %d "$REPO_ROOT")" ]] \
    || die "$SHOWN_WORK_DIR is on another file system than flake.lock, so the lock cannot be replaced in one step;" \
      "flake.lock is unchanged; keep .cache/ inside the checkout's file system"
}

# The data pinned now is counted only when it is in the store: it is not fetched again for a count.
describe_pinned_data() {
  if ! print_audit_shell_values --offline --reference-lock-file "$WORK_DIR/read.lock" \
    >"$WORK_DIR/before" 2>"$WORK_DIR/before.log"; then
    note_before_not_counted "the data pinned now is not in the store, so it is not counted"
  elif ! print_counts before; then
    note_before_not_counted "the data pinned now cannot be counted"
  fi
}

# The line names its log, so the run's folder is kept for it (remove_stale_runs removes it later).
note_before_not_counted() {
  KEEP_WORK_DIR=1
  printf 'before: %s (%s/before.log)\n' "$1" "$SHOWN_WORK_DIR"
}

# Writes the lock with only the advisory inputs moved; nix writes nothing when they are already the newest. A TTL of 0
# makes nix ask GitHub for the newest commits instead of reusing its answer of the last hour.
write_new_lock() {
  cp "$WORK_DIR/read.lock" "$WORK_DIR/new.lock"
  nix flake update "${ADVISORY_INPUTS[@]}" --flake "$REPO_ROOT" --option tarball-ttl 0 \
    --reference-lock-file "$WORK_DIR/read.lock" --output-lock-file "$WORK_DIR/new.lock"
}

# Without the counts nothing would show data that finds less, so a refresh that cannot count installs nothing.
describe_new_data() {
  print_audit_shell_values --reference-lock-file "$WORK_DIR/new.lock" >"$WORK_DIR/after" 2>"$WORK_DIR/after.log" \
    || die "the audit shell cannot be built from the new data ($SHOWN_WORK_DIR/after.log); flake.lock is unchanged"
  print_counts after \
    || die "the new data cannot be counted ($SHOWN_WORK_DIR/after.log); flake.lock is unchanged; report the log"
}

# Prints the newest advisory's date and the number of records of both sources, read from the data that the values
# print_audit_shell_values wrote to <label> name, or fails with the reason in <label>.log. It runs in a shell of its
# own (the parentheses), so the values it reads stay there.
print_counts() (
  label=$1
  read_audit_shell_values "$WORK_DIR/$label" 2>>"$WORK_DIR/$label.log" || exit 1
  crates="$(describe_data crates "$CTXM_RUSTSEC_ADVISORIES" "$WORK_DIR/$label.log")" || exit 1
  npm="$(describe_data npm "$CTXM_NPM_ADVISORIES" "$WORK_DIR/$label.log")" || exit 1
  read -r crates_day crates_records _ <<<"$crates"
  read -r npm_day npm_records _ <<<"$npm"
  printf '%-7s crates %s, %s advisories (RustSec); npm %s, %s records (GitHub)\n' \
    "$label:" "$crates_day" "$crates_records" "$npm_day" "$npm_records"
  print_left_out "$label: crates advisories" "$crates"
  print_left_out "$label: npm records" "$npm"
)

# The audit's controls on the new data, with the tools of the shell built from the new lock: data that lost a
# control's advisory would fail every audit after it, so it is not installed. In a shell of its own (the
# parentheses), which takes the new shell's values; its refusal becomes one line of the refresh.
require_controls_on_new_data() {
  (read_audit_shell_values "$WORK_DIR/after" && require_controls_found) 2>"$WORK_DIR/controls.log" \
    || die "the new data fails the audit's controls: $(sed -n '$s/^error: //p' "$WORK_DIR/controls.log");" \
      "flake.lock is unchanged; report the log if a later refresh says the same ($SHOWN_WORK_DIR/controls.log)"
}

# Renames the new lock from the run's folder over flake.lock in one step, so an interrupted refresh leaves the old one
# whole and stages nothing outside the ignored .cache/ (one file system: require_lock_replaceable_in_one_step). A
# flake.lock that changed since it was read (a checkout, a merge) is left as it is.
replace_lock() {
  chmod --reference="$LOCK" "$WORK_DIR/new.lock"
  cmp -s "$WORK_DIR/read.lock" "$LOCK" \
    || die "flake.lock changed while the refresh ran; it is left as it is now; run $(shown_script_path) again"
  mv -f "$WORK_DIR/new.lock" "$LOCK"
}

# The run's folder stays when the refresh failed or a line named a log there, for that log.
clean_up() {
  if [[ -n "$FINISHED" && -z "$KEEP_WORK_DIR" ]]; then
    rm -rf "$WORK_DIR"
  fi
}

main "$@"
