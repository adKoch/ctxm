# shellcheck shell=bash
# What the flake's audit shell gives the dependency audit (docs/scripts.md, The dependency audit): its two tools and
# the advisory data they read. Sourced after common.sh by scripts/audit.sh and scripts/update-advisories.sh.

# The audit shell's variables: the data, the RustSec tree and osv-scanner's npm database, then the tool that reads
# each, cargo-audit and osv-scanner, by its path in the store.
readonly AUDIT_SHELL_VARIABLES=(CTXM_RUSTSEC_ADVISORIES CTXM_NPM_ADVISORIES CTXM_CARGO_AUDIT CTXM_OSV_SCANNER)

# Prints the values the flake gives those variables, one per line in that order, after building what they name.
# Arguments are options of `nix develop`: `--offline`, or `--reference-lock-file <lock>` for another lock than
# flake.lock. The flake is asked, never the environment: a shell keeps the values it was entered with. flake.lock is
# never written.
print_audit_shell_values() {
  nix develop --no-write-lock-file "$@" "$REPO_ROOT#audit" --command printenv "${AUDIT_SHELL_VARIABLES[@]}"
}

# Sets the audit shell's variables to the values print_audit_shell_values wrote to the file; fails when the file
# does not hold one line for each.
# Usage: read_audit_shell_values <file>
read_audit_shell_values() {
  local variable
  for variable in "${AUDIT_SHELL_VARIABLES[@]}"; do
    IFS= read -r "${variable?}" || return 1
  done <"$1"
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
