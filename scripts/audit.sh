#!/usr/bin/env bash
# Audits the locked dependencies against the advisory data flake.lock pins (network-security rule 12; docs/scripts.md,
# The dependency audit): Cargo.lock with cargo-audit, web/package-lock.json with osv-scanner. A known-vulnerable
# dependency fails it, named with its version and the advisory; advisories that name no vulnerability (unsound,
# unmaintained) are printed as warnings. It prints the day flake.lock records for each source of the data.
# It never fetches: the tools read only the audit shell's data, and scripts/update-advisories.sh alone moves that.
# No answer is never a pass:
# - the shell must hold the data this flake.lock pins (one entered before a refresh does not);
# - each tool must first find a known advisory in a seeded lock (scripts/audit/controls/): missing, empty or cut data
#   fails there;
# - a tool and the reading of its report must agree, on "nothing known" (0) or on "vulnerable" (1).
# Text of an advisory or a lock reaches the terminal only through scripts/audit/findings.mjs, which escapes it. What
# the tools print goes to .cache/audit/, the only place this script writes.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_named_shell audit "$@"
ensure_budget "$@"
# shellcheck source=lib/advisories.sh
source "$REPO_ROOT/scripts/lib/advisories.sh"

readonly WORK_DIR="$CACHE_DIR/audit"
readonly SHOWN_WORK_DIR="${WORK_DIR#"$REPO_ROOT"/}"
readonly PARTS_DIR="$REPO_ROOT/scripts/audit"
vulnerabilities=0

main() {
  prepare_work_dir
  require_shell_of_this_lock
  print_data_days
  require_control_found crates "$PARTS_DIR/controls/crates.lock" 'time 0.1.43 RUSTSEC-2020-0071'
  require_control_found npm "$PARTS_DIR/controls/npm.json" 'lodash 4.17.20 GHSA-35jh-r3h4-6jhm'
  audit_lock crates Cargo.lock
  audit_lock npm web/package-lock.json
  conclude
}

# The tools run in this folder with an empty home and configurations written here: cargo-audit's only turns off its
# check for yanked crates (it asks crates.io), osv-scanner's is empty. No configuration of the host or the repository
# is read, so none can ignore an advisory.
prepare_work_dir() {
  rm -rf "$WORK_DIR"
  mkdir -p "$WORK_DIR/home" "$WORK_DIR/cargo-home"
  printf '[yanked]\nenabled = false\n' >"$WORK_DIR/cargo-home/audit.toml"
  : >"$WORK_DIR/osv-scanner.toml"
}

require_shell_of_this_lock() {
  local pinned
  pinned="$(print_flake_advisories --offline 2>"$WORK_DIR/nix.log")" \
    || die "the audit shell of this checkout cannot be read without the network ($SHOWN_WORK_DIR/nix.log);" \
      "leave this shell and run $(shown_script_path) again"
  [[ "$pinned" == "$(printenv "${ADVISORY_VARIABLES[@]}")" ]] \
    || die "this shell holds other advisory data than flake.lock pins; leave it and run $(shown_script_path) again"
}

# The days come from the lock, not from the data: the locked hash does not cover them.
print_data_days() {
  printf 'advisory data: crates %s (RustSec), npm %s (GitHub): the days flake.lock records\n' \
    "$CTXM_RUSTSEC_ADVISORIES_DAY" "$CTXM_NPM_ADVISORIES_DAY"
}

# A control: the data must find the known advisory (`<package> <version> <advisory>`) in the seeded lock.
require_control_found() {
  local ecosystem=$1 seeded_lock=$2 known=$3
  write_findings "$ecosystem" "$seeded_lock" "control-$ecosystem"
  grep -q "^vulnerable $known " "$WORK_DIR/control-$ecosystem.findings" \
    || die "the $ecosystem advisory data does not find $known in ${seeded_lock#"$REPO_ROOT"/}:" \
      "the data is missing, empty or cut, or the advisory was withdrawn"
  printf 'control: the %s data finds %s\n' "$ecosystem" "$known"
}

audit_lock() {
  local ecosystem=$1 lock=$2 found
  write_findings "$ecosystem" "$REPO_ROOT/$lock" "$ecosystem"
  sed "s|^|$lock: |" "$WORK_DIR/$ecosystem.findings"
  found="$(grep -c '^vulnerable ' "$WORK_DIR/$ecosystem.findings" || true)"
  printf '%s: known vulnerabilities: %s\n' "$lock" "$found"
  vulnerabilities=$((vulnerabilities + found))
}

conclude() {
  ((vulnerabilities == 0)) \
    || die "the locked dependencies have known vulnerabilities ($vulnerabilities, listed above);" \
      "one blocks a merge, and changing a dependency is the owner's decision"
  printf 'no known vulnerability in the locked dependencies\n'
}

# Scans the lock and writes its findings to <name>.findings. The tool's exit code and the reading of its report
# (scripts/audit/report.mjs) must be the same, 0 or 1: a tool that failed, a report that cannot be read and a
# disagreement are no answer.
write_findings() {
  local ecosystem=$1 lock=$2 name=$3 tool_status=0 report_status=0
  "scan_$ecosystem" "$lock" >"$WORK_DIR/$name.json" 2>"$WORK_DIR/$name.log" || tool_status=$?
  node "$PARTS_DIR/report.mjs" "$ecosystem" "$WORK_DIR/$name.json" >"$WORK_DIR/$name.findings" \
    2>>"$WORK_DIR/$name.log" || report_status=$?
  ((tool_status <= 1 && tool_status == report_status)) \
    || die "no answer for ${lock#"$REPO_ROOT"/}: the tool ended with $tool_status, the reading of its report with" \
      "$report_status ($SHOWN_WORK_DIR/$name.log)"
}

scan_crates() {
  run_tool cargo-audit audit --no-fetch --db "$CTXM_RUSTSEC_ADVISORIES" --file "$1" --json
}

# The `package-lock.json:` prefix names the format, so the seeded lock needs no lock's name.
scan_npm() {
  run_tool osv-scanner scan source --offline --config "$WORK_DIR/osv-scanner.toml" \
    --local-db-path "$CTXM_NPM_ADVISORIES" --format json --lockfile "package-lock.json:$1"
}

# Runs a tool in the work folder (cargo-audit reads .cargo/audit.toml of where it runs) with nothing of the caller's
# environment but PATH: no proxy, no token, no setting of the host's.
run_tool() {
  (cd "$WORK_DIR" && env -i PATH="$PATH" HOME="$WORK_DIR/home" CARGO_HOME="$WORK_DIR/cargo-home" "$@")
}

main "$@"
