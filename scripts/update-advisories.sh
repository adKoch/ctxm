#!/usr/bin/env bash
# Refreshes the advisory data the dependency audit reads (docs/scripts.md, The dependency audit): moves the two
# advisory inputs of flake.lock, and no other input, to their newest commits. It is the only script that fetches
# advisory data, and the fetch counts in its time budget. It prints the day and the number of records of both sources
# before and after: no lower bound is set for them, so a sharp drop is the only sign of data that finds less.
# All or nothing: the new lock is written to .cache/update-advisories/, the audit shell is built from it, and only
# then does it replace flake.lock. Afterwards run scripts/audit.sh and commit flake.lock by itself (nix rule 3).
# It runs in the default shell: it must work when the data pinned now can no longer be fetched or built.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/advisories.sh
source "$REPO_ROOT/scripts/lib/advisories.sh"

readonly WORK_DIR="$CACHE_DIR/update-advisories"
readonly SHOWN_WORK_DIR="${WORK_DIR#"$REPO_ROOT"/}"
readonly LOCK="$REPO_ROOT/flake.lock"
readonly NEW_LOCK="$WORK_DIR/flake.lock"
readonly ADVISORY_INPUTS=(advisories-rustsec advisories-github)

main() {
  rm -rf "$WORK_DIR"
  mkdir -p "$WORK_DIR"
  describe_pinned_data
  write_new_lock
  if cmp -s "$NEW_LOCK" "$LOCK"; then
    printf 'the advisory data is already the newest; flake.lock is unchanged\n'
    return
  fi
  describe_new_data
  cp "$NEW_LOCK" "$LOCK"
  printf 'flake.lock pins the new data; run scripts/audit.sh, then commit flake.lock by itself\n'
}

# The data pinned now is counted only when it is in the store: it is not fetched again for a count.
describe_pinned_data() {
  if print_flake_advisories --offline >"$WORK_DIR/before" 2>"$WORK_DIR/before.log"; then
    print_counts before
  else
    printf 'before: the data pinned now is not in the store, so it is not counted (%s/before.log)\n' "$SHOWN_WORK_DIR"
  fi
}

# Writes the lock with only the advisory inputs moved; nix writes nothing when they are already the newest.
write_new_lock() {
  cp "$LOCK" "$NEW_LOCK"
  nix flake update "${ADVISORY_INPUTS[@]}" --flake "$REPO_ROOT" --output-lock-file "$NEW_LOCK"
}

describe_new_data() {
  print_flake_advisories --reference-lock-file "$NEW_LOCK" >"$WORK_DIR/after" 2>"$WORK_DIR/after.log" \
    || die "the audit shell cannot be built from the new data ($SHOWN_WORK_DIR/after.log); flake.lock is unchanged"
  print_counts after
}

# Prints the day and the number of records of both sources from the values print_flake_advisories wrote.
print_counts() {
  local label=$1 values crates npm
  mapfile -t values <"$WORK_DIR/$label"
  crates="$(count_rustsec_advisories "${values[0]}")"
  npm="$(node "$REPO_ROOT/scripts/audit/zip-records.mjs" "${values[2]}/osv-scanner/npm/all.zip")"
  printf '%-7s crates %s, %s advisories (RustSec); npm %s, %s records (GitHub)\n' \
    "$label:" "${values[1]}" "$crates" "${values[3]}" "$npm"
}

# The advisories cargo-audit loads: one Markdown file each, for crates and for Rust itself.
count_rustsec_advisories() {
  find "$1/crates" "$1/rust" -type f -name '*.md' | wc -l
}

main "$@"
