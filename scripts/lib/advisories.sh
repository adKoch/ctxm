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
