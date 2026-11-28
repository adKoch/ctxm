# shellcheck shell=bash
# The scanning half of the dependency audit, shared by scripts/audit.sh and scripts/update-advisories.sh (which runs
# the controls on new data before it installs it): the two tools, each started by the path its variable gives and
# never by name, the reading of their reports, and the controls. Sourced after common.sh and lib/advisories.sh, with
# WORK_DIR and SHOWN_WORK_DIR naming the run's folder and the audit shell's variables holding the tools and the data
# to scan with.

readonly AUDIT_PARTS="$REPO_ROOT/scripts/audit"
# Each control: its ecosystem, its seeded lock in controls/ and the finding the data must give there, as
# `<package> <version> <advisory>` (scripts/audit/controls/README.md).
readonly AUDIT_CONTROLS=(
  'crates crates.lock time 0.1.43 RUSTSEC-2020-0071'
  'npm npm.json lodash 4.17.20 GHSA-35jh-r3h4-6jhm'
)

# The tools run in the run's folder with an empty home and configurations written there: cargo-audit's only turns
# off its check for yanked crates (it asks crates.io), osv-scanner's is empty. No configuration of the host or the
# repository is read, so none can ignore an advisory, and nothing can be planted in the folder before the run.
prepare_tool_folders() {
  mkdir -p "$WORK_DIR/home" "$WORK_DIR/cargo-home"
  printf '[yanked]\nenabled = false\n' >"$WORK_DIR/cargo-home/audit.toml"
  : >"$WORK_DIR/osv-scanner.toml"
}

# The controls: each tool must find a long-known advisory in a seeded lock, or its data is missing, empty or cut.
# They are read without the accepted-advisory list, so no entry of it can stand in for data that finds nothing.
require_controls_found() {
  local control ecosystem seeded_lock known
  for control in "${AUDIT_CONTROLS[@]}"; do
    read -r ecosystem seeded_lock known <<<"$control"
    require_control_found "$ecosystem" "$AUDIT_PARTS/controls/$seeded_lock" "$known"
  done
}

require_control_found() {
  local ecosystem=$1 seeded_lock=$2 known=$3
  write_control_findings "$ecosystem" "$seeded_lock" "control-$ecosystem"
  count_agreed_findings "$seeded_lock" "control-$ecosystem" >/dev/null
  grep -q "^vulnerable $known " "$WORK_DIR/control-$ecosystem.findings" \
    || die "the $ecosystem advisory data does not find $known in ${seeded_lock#"$REPO_ROOT"/}:" \
      "the data is missing, empty or cut, or the advisory was withdrawn"
  printf 'control: the %s data finds %s\n' "$ecosystem" "$known"
}

# Scans the lock and writes the tool's report to <name>.json, what it says to <name>.log and its exit code to
# <name>.status.
# Usage: scan_lock <ecosystem> <lock> <name>
scan_lock() {
  local tool_status=0
  "scan_$1" "$2" >"$WORK_DIR/$3.json" 2>"$WORK_DIR/$3.log" || tool_status=$?
  printf '%s\n' "$tool_status" >"$WORK_DIR/$3.status"
}

# A control's findings: the seeded lock scanned and its report read without the accepted-advisory list, into
# <name>.findings, the answer in the last line. scripts/audit/report.mjs answers (exit 0) only when the tool's exit
# code and its report agree; any other end of it is no answer.
# Usage: write_control_findings <ecosystem> <seeded lock> <name>
write_control_findings() {
  local ecosystem=$1 seeded_lock=$2 name=$3 report_status=0
  scan_lock "$ecosystem" "$seeded_lock" "$name"
  node "$AUDIT_PARTS/report.mjs" "$ecosystem" "$WORK_DIR/$name.json" "$(<"$WORK_DIR/$name.status")" \
    >"$WORK_DIR/$name.findings" 2>>"$WORK_DIR/$name.log" || report_status=$?
  require_report_read "$seeded_lock" "$name" "$report_status"
}

# Usage: require_report_read <lock> <name> <report.mjs's exit code>
require_report_read() {
  (($3 == 0)) \
    || refuse_no_answer "$1" "$2" "the tool ended with $(<"$WORK_DIR/$2.status"), the reading of its report with $3"
}

# Prints the number of findings left vulnerable in <name>.findings once the findings the tool gave, vulnerable and
# accepted, agree with the answer in the last line and with the tool's exit code: "vulnerable" and 1 need at least
# one, "none" and 0 need none. That number decides the exit, so it never says less than the tool did, but for the
# accepted ones.
count_agreed_findings() {
  local lock=$1 name=$2 answer found tool_status
  answer="$(tail -n 1 "$WORK_DIR/$name.findings")"
  found="$(grep -cE '^(vulnerable|accepted) ' "$WORK_DIR/$name.findings" || true)"
  tool_status="$(<"$WORK_DIR/$name.status")"
  case "$tool_status:$answer:$((found > 0))" in
    '1:answer vulnerable:1' | '0:answer none:0') count_findings vulnerable "$name" ;;
    *) refuse_no_answer "$lock" "$name" \
      "the tool ended with $tool_status and $found findings were counted, which its report's answer does not match" ;;
  esac
}

# Prints how many lines of the kind (`vulnerable`, `accepted`, `unmatched`) <name>.findings holds.
# Usage: count_findings <kind> <name>
count_findings() {
  grep -c "^$1 " "$WORK_DIR/$2.findings" || true
}

# A lock without an answer: which one, why, and the log of the run's folder, which stays for it.
refuse_no_answer() {
  die "no answer for ${1#"$REPO_ROOT"/}: $3 ($SHOWN_WORK_DIR/$2.log)"
}

scan_crates() {
  run_tool "$CTXM_CARGO_AUDIT" audit --no-fetch --db "$CTXM_RUSTSEC_ADVISORIES" --file "$1" --json
}

# The `package-lock.json:` prefix names the format, so the seeded lock needs no lock's name.
scan_npm() {
  run_tool "$CTXM_OSV_SCANNER" scan source --offline --config "$WORK_DIR/osv-scanner.toml" \
    --local-db-path "$CTXM_NPM_ADVISORIES" --format json --lockfile "package-lock.json:$1"
}

# Runs a tool, named by its path, in the work folder (cargo-audit reads .cargo/audit.toml of where it runs) with
# nothing of the caller's environment but PATH: no proxy, no token, no setting of the host's.
run_tool() {
  (cd "$WORK_DIR" && env -i PATH="$PATH" HOME="$WORK_DIR/home" CARGO_HOME="$WORK_DIR/cargo-home" "$@")
}

# Prints `<newest day> <records>` for the ecosystem's data, then `<left out> <name> <date>` when records had no usable
# date (scripts/audit/describe-data.mjs), or fails with the reason in the log.
# Usage: describe_data <ecosystem> <data> <log>
describe_data() {
  node "$AUDIT_PARTS/describe-data.mjs" "$1" "$2" 2>>"$3"
}

# Prints, for a description of describe_data that left records out, the line that says so; nothing otherwise.
# Usage: print_left_out <what the records are> <description>
print_left_out() {
  local left_out first
  read -r _ _ left_out first <<<"$2"
  [[ -n "$left_out" ]] || return 0
  printf '%s without a usable date, never taken as the newest: %s; the first is %s\n' "$1" "$left_out" "$first"
}
