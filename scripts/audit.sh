#!/usr/bin/env bash
# Audits the locked dependencies against the advisory data flake.lock pins (network-security rule 12; docs/audit.md):
# Cargo.lock with cargo-audit, web/package-lock.json with osv-scanner. A known-vulnerable
# dependency fails it, named with its version and the advisory; advisories that name no vulnerability (unsound,
# unmaintained) are printed as warnings. A finding the accepted-advisory list accepts is printed as accepted, with
# its reason, and does not fail it; an entry of the list no finding matches does. It prints the newest advisory's own
# date in each database.
# It never fetches: the tools read only the audit shell's data, and scripts/update-advisories.sh alone moves that.
# No answer is never a pass:
# - the shell must hold the tools and the data this flake.lock pins (one entered before a refresh is entered again
#   first, by ensure_named_shell), and the tools are started by the paths it gives, never by name;
# - each tool must first find a known advisory in a seeded lock (scripts/audit/controls/): missing, empty or cut data
#   fails there;
# - a tool and the reading of its report must agree, on "nothing known" (0) or on "vulnerable" (1)
#   (scripts/audit/answer.mjs), and the findings counted must agree with that answer.
# Text of an advisory, a lock or the list reaches the terminal only through scripts/audit/findings.mjs, which escapes
# it. What the tools print goes to a folder of this run under .cache/audit/, the only place this script writes: two
# audits in one checkout never share one (nix rule 8).
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_named_shell audit "$@"
ensure_budget "$@"
# shellcheck source=lib/advisories.sh
source "$REPO_ROOT/scripts/lib/advisories.sh"
# shellcheck source=lib/advisories-scan.sh
source "$REPO_ROOT/scripts/lib/advisories-scan.sh"

readonly AUDITS_DIR="$CACHE_DIR/audit"
# The locks audited, each `<ecosystem> <lock>`: the lock from the repository's root, as the findings and the
# accepted-advisory list name it.
readonly AUDITED_LOCKS=('crates Cargo.lock' 'npm web/package-lock.json')
readonly ACCEPTED_LIST=scripts/audit/accepted-advisories.jsonl
WORK_DIR=""
SHOWN_WORK_DIR=""
ANSWERED=""
vulnerabilities=0
accepted=0
unmatched=0

main() {
  prepare_work_dir
  trap remove_work_dir_once_answered EXIT
  require_shell_of_this_lock
  require_accepted_list_usable
  print_newest_dates
  require_controls_found
  audit_each_lock
  conclude
}

# A new folder of this run, where the tools run and their output goes.
prepare_work_dir() {
  mkdir -p "$AUDITS_DIR"
  remove_stale_runs "$AUDITS_DIR"
  WORK_DIR="$(mktemp -d "$AUDITS_DIR/run.XXXXXX")"
  SHOWN_WORK_DIR="${WORK_DIR#"$REPO_ROOT"/}"
  prepare_tool_folders
}

# The flake is asked what the audit shell holds and each variable of this shell is compared with it, the tools'
# paths too: ensure_named_shell enters a shell of an older flake again, so a difference here means variables set by
# hand, which are refused: they would run the flake's tools on the flake's data or nothing.
require_shell_of_this_lock() {
  local variable pinned
  print_audit_shell_values --offline >"$WORK_DIR/pinned" 2>"$WORK_DIR/nix.log" \
    || die "the audit shell of this checkout cannot be read without the network ($SHOWN_WORK_DIR/nix.log);" \
      "leave this shell and run $(shown_script_path) again"
  for variable in "${AUDIT_SHELL_VARIABLES[@]}"; do
    IFS= read -r pinned || pinned=""
    [[ -n "$pinned" && "${!variable-}" == "$pinned" ]] || refuse_shell_of_other_lock "$variable"
  done <"$WORK_DIR/pinned"
}

# Usage: refuse_shell_of_other_lock <the variable that differs>
refuse_shell_of_other_lock() {
  local held='audit tools'
  [[ "$1" != *_ADVISORIES ]] || held='advisory data'
  die "this shell holds other $held than flake.lock pins; leave it and run $(shown_script_path) again"
}

# Before anything is audited: every entry of the list is whole and names a lock audited here, so each is judged.
# The refusal names the list and the line (scripts/audit/check-accepted.mjs).
require_accepted_list_usable() {
  local audited locks=() check_status=0
  for audited in "${AUDITED_LOCKS[@]}"; do
    locks+=("${audited#* }")
  done
  (cd "$REPO_ROOT" && node "$AUDIT_PARTS/check-accepted.mjs" "$ACCEPTED_LIST" "${locks[@]}") \
    2>"$WORK_DIR/accepted.log" || check_status=$?
  ((check_status == 0)) || refuse_accepted_list "$check_status"
}

# check-accepted.mjs ends with 2, and says why in one line, for a list it cannot use; any other end, or 2 without a
# word, is a failure of the check, which is not blamed on the list.
# Usage: refuse_accepted_list <check-accepted.mjs's exit code>
refuse_accepted_list() {
  local said
  said="$(head -n 1 "$WORK_DIR/accepted.log")"
  if (($1 == 2)) && [[ -n "$said" ]]; then
    die "$said; nothing was audited; correct the list in a reviewed change (docs/audit.md, Accepted advisories)"
  fi
  die "$ACCEPTED_LIST could not be checked: scripts/audit/check-accepted.mjs ended with $1" \
    "($SHOWN_WORK_DIR/accepted.log); nothing was audited; report the log"
}

# The dates come from the data, which the locked hash covers: the newest advisory's own date in each database.
print_newest_dates() {
  local crates npm
  crates="$(describe_data crates "$CTXM_RUSTSEC_ADVISORIES" "$WORK_DIR/dates.log")" || refuse_undated crates
  npm="$(describe_data npm "$CTXM_NPM_ADVISORIES" "$WORK_DIR/dates.log")" || refuse_undated npm
  printf "advisory data: crates %s (RustSec), npm %s (GitHub): the newest advisory's date in each\n" \
    "${crates%% *}" "${npm%% *}"
  print_left_out 'advisory data: crates advisories' "$crates"
  print_left_out 'advisory data: npm records' "$npm"
}

refuse_undated() {
  die "the $1 advisory data cannot be dated ($SHOWN_WORK_DIR/dates.log): it cannot be read, or no record of it has" \
    "a usable date; refresh the data (scripts/update-advisories.sh)"
}

audit_each_lock() {
  local audited
  for audited in "${AUDITED_LOCKS[@]}"; do
    audit_lock "${audited% *}" "${audited#* }"
  done
}

audit_lock() {
  local ecosystem=$1 lock=$2 found
  write_lock_findings "$ecosystem" "$lock"
  found="$(count_agreed_findings "$REPO_ROOT/$lock" "$ecosystem")"
  sed -e '/^answer /d' -e "s|^|$lock: |" "$WORK_DIR/$ecosystem.findings"
  printf '%s: known vulnerabilities: %s\n' "$lock" "$found"
  vulnerabilities=$((vulnerabilities + found))
  accepted=$((accepted + $(count_findings accepted "$ecosystem")))
  unmatched=$((unmatched + $(count_findings unmatched "$ecosystem")))
}

# The project's lock scanned and its report read with the accepted-advisory list's entries for that lock, into
# <ecosystem>.findings, the answer in the last line (as write_control_findings, which reads without the list).
# Usage: write_lock_findings <ecosystem> <lock from the repository's root>
write_lock_findings() {
  local ecosystem=$1 lock=$2 report_status=0
  scan_lock "$ecosystem" "$REPO_ROOT/$lock" "$ecosystem"
  node "$AUDIT_PARTS/report.mjs" "$ecosystem" "$WORK_DIR/$ecosystem.json" "$(<"$WORK_DIR/$ecosystem.status")" \
    "$lock" "$REPO_ROOT/$ACCEPTED_LIST" >"$WORK_DIR/$ecosystem.findings" 2>>"$WORK_DIR/$ecosystem.log" \
    || report_status=$?
  require_report_read "$REPO_ROOT/$lock" "$ecosystem" "$report_status"
}

# Every lock answered: the run's folder is no longer needed, whatever the answer.
conclude() {
  ANSWERED=1
  ((vulnerabilities == 0)) \
    || die "the locked dependencies have known vulnerabilities ($vulnerabilities, listed above);" \
      "one blocks a merge, and changing a dependency is the owner's decision"
  ((unmatched == 0)) \
    || die "$ACCEPTED_LIST accepts advisories the audit does not find ($unmatched, listed above as unmatched);" \
      "take their entries out in a reviewed change"
  print_pass
}

print_pass() {
  if ((accepted == 0)); then
    printf 'no known vulnerability in the locked dependencies\n'
  else
    printf 'no known vulnerability in the locked dependencies but the accepted ones (%s, listed above)\n' "$accepted"
  fi
}

# A run that answered leaves nothing behind; one that gave no answer keeps its folder, which its error line names.
remove_work_dir_once_answered() {
  if [[ -n "$ANSWERED" ]]; then
    rm -rf "$WORK_DIR"
  fi
}

main "$@"
