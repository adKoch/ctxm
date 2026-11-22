# shellcheck shell=bash
# The advisory data the flake pins for the dependency audit (docs/scripts.md, The dependency audit). Sourced after
# common.sh by scripts/audit.sh and scripts/update-advisories.sh.

# The audit shell's variables for the data: the RustSec tree and osv-scanner's npm database, each with the day
# flake.lock records for its source.
readonly ADVISORY_VARIABLES=(
  CTXM_RUSTSEC_ADVISORIES CTXM_RUSTSEC_ADVISORIES_DAY CTXM_NPM_ADVISORIES CTXM_NPM_ADVISORIES_DAY
)

# Prints the values the flake gives those variables, one per line in that order, after building what they name.
# Arguments are options of `nix develop`: `--offline`, or `--reference-lock-file <lock>` for another lock than
# flake.lock. The flake is asked, never the environment: a shell keeps the values it was entered with. flake.lock is
# never written.
print_flake_advisories() {
  nix develop --no-write-lock-file "$@" "$REPO_ROOT#audit" --command printenv "${ADVISORY_VARIABLES[@]}"
}

# The longest time budget a script can have (scripts/lib/budget.sh), in minutes, rounded up: no run of the audit or
# the refresh is still going after it.
readonly LONGEST_RUN_MINUTES=$(((LONGEST_BUDGET_SECONDS + 59) / 60))

# Removes the run folders under the given folder that are older than any run can be: the ones kept after a refresh or
# an audit that ended without an answer, or with a line naming a log there. A run still going is never that old.
# Another run may remove the same folders at the same time: one that vanished while this looked is no failure.
remove_stale_runs() {
  find "$1" -ignore_readdir_race -mindepth 1 -maxdepth 1 -type d -name 'run.*' -mmin "+$LONGEST_RUN_MINUTES" \
    -exec rm -rf {} +
}
