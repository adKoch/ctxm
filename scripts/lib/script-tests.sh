# shellcheck shell=bash
# The test files of scripts/, each named: node --test passes on a name that matches no file, and a folder that lost
# one file still finds the others, so a file found only by a pattern could vanish unnoticed. Every file named here
# must be present, and every `*.test.mjs` under scripts/ must be named here: a new one is added. Sourced after
# common.sh.

# The abuse cases of the browser check's guards (wiki/pages/web-ui/checks/browser-drivers/boundary.md).
readonly BROWSER_GUARD_TESTS=(
  scripts/browser/tests/at-exit.test.mjs
  scripts/browser/tests/call-sites.test.mjs
  scripts/browser/tests/children.test.mjs
  scripts/browser/tests/devtools.test.mjs
  scripts/browser/tests/fixtures.test.mjs
  scripts/browser/tests/guards.test.mjs
  scripts/browser/tests/listeners.test.mjs
  scripts/browser/tests/start.test.mjs
)
# shellcheck disable=SC2034 # read by scripts/test.sh, which sources this file
readonly SCRIPT_TESTS=(
  scripts/audit/tests/accepted.test.mjs
  scripts/audit/tests/advisory-dates.test.mjs
  scripts/audit/tests/answer.test.mjs
  scripts/audit/tests/audit-accepted.test.mjs
  scripts/audit/tests/audit-answers.test.mjs
  scripts/audit/tests/audit-isolation.test.mjs
  scripts/audit/tests/audit-refusals.test.mjs
  scripts/audit/tests/escaping.test.mjs
  scripts/audit/tests/readers.test.mjs
  scripts/audit/tests/refresh-installs.test.mjs
  scripts/audit/tests/refresh-isolation.test.mjs
  scripts/audit/tests/refresh-refusals.test.mjs
  scripts/audit/tests/report.test.mjs
  scripts/audit/tests/zip-count.test.mjs
  scripts/audit/tests/zip-files.test.mjs
  "${BROWSER_GUARD_TESTS[@]}"
  scripts/lib/tests/budget-holder-kill.test.mjs
  scripts/lib/tests/budget-refusals.test.mjs
  scripts/lib/tests/budget-reused-number.test.mjs
  scripts/lib/tests/budget-start.test.mjs
  scripts/lib/tests/budget-stop.test.mjs
  scripts/lib/tests/budget-terminal.test.mjs
  scripts/lib/tests/default-shell-audit.test.mjs
  scripts/lib/tests/default-shell-check.test.mjs
  scripts/lib/tests/default-shell-named.test.mjs
  scripts/lib/tests/flake-hash.test.mjs
  scripts/lib/tests/focused-tests.test.mjs
  scripts/lib/tests/hidden-characters.test.mjs
  scripts/lib/tests/release-notes.test.mjs
  scripts/lib/tests/release.test.mjs
  scripts/lib/tests/script-checks.test.mjs
  scripts/lib/tests/script-tests.test.mjs
  scripts/lib/tests/shell-entry.test.mjs
  scripts/lib/tests/wiki-check.test.mjs
  scripts/lib/tests/write-code-point.test.mjs
)

# Ends the script with one `error:` line unless the folder (from the repository's root) holds every test file of the
# list and no `*.test.mjs` beside them; the line ends with what that means for the caller's run.
# Usage: require_tests_as_named <consequence> <folder> <file> ...
require_tests_as_named() {
  local consequence=$1 folder=$2
  shift 2
  require_test_files "$consequence" "$@"
  require_no_unnamed_test "$consequence" "$folder" "$@"
}

require_test_files() {
  local consequence=$1 file missing=()
  shift
  for file in "$@"; do
    [[ -f "$REPO_ROOT/$file" ]] || missing+=("$file")
  done
  ((${#missing[@]} == 0)) && return
  die "test files missing: ${missing[*]}; restore them (scripts/lib/script-tests.sh names them); $consequence"
}

# A test file is run by its name in the list, so one that is not named there would never run. The names found come
# from the file system: each is printed quoted when it is not a plain word.
require_no_unnamed_test() {
  local consequence=$1 folder=$2 file found unnamed=()
  shift 2
  mapfile -d '' found < <(cd "$REPO_ROOT" && find "$folder" -name '*.test.mjs' -print0 | sort -z)
  wait "$!" || refuse_unreadable_folder "$folder" "$consequence"
  for file in "${found[@]}"; do
    is_among "$file" "$@" || unnamed+=("$(printf '%q' "$file")")
  done
  ((${#unnamed[@]} == 0)) && return
  die "test files not named in scripts/lib/script-tests.sh: ${unnamed[*]}; name them there; $consequence"
}

# A folder find could not read (above, on stderr) may hide a test file, so the list found is not taken as whole.
refuse_unreadable_folder() {
  die "the test files under $1 could not all be listed (above); make every folder there readable; $2"
}

# Ends the script with one `error:` line unless the file is one of the list, written as the list writes it, and is
# there. The name comes from the caller's command line: it is printed quoted when it is not a plain word.
# Usage: require_named_test <consequence> <file> <file of the list> ...
require_named_test() {
  local consequence=$1 file=$2
  shift 2
  is_among "$file" "$@" || refuse_unnamed_test "$file" "$consequence"
  require_test_files "$consequence" "$file"
}

refuse_unnamed_test() {
  die "test file not named in scripts/lib/script-tests.sh: $(printf '%q' "$1"); give it as that list writes it" \
    "(from the repository's root), or name it there; $2"
}

# Usage: is_among <word> <word of the list> ...
is_among() {
  local word=$1 listed
  shift
  for listed in "$@"; do
    [[ "$listed" == "$word" ]] && return
  done
  return 1
}

# Ends the script with one `error:` line, naming the files, when the TAP report (node --test --test-reporter=tap, on
# standard input) shows a test file that held no test, or ends without its plan line (`1..<count>`, Node's last
# line at the top level): a report cut short says nothing of the files it lacks.
# Usage: require_tests_in_each_file <consequence> <report
require_tests_in_each_file() {
  local consequence=$1 report empty
  report="$(cat)"
  if ! grep -qE '^1\.\.[0-9]+$' <<<"$report"; then
    die "the TAP report of the tests ended before its plan line; run them again; $consequence"
  fi
  empty="$(test_files_without_test <<<"$report")"
  [[ -z "$empty" ]] && return
  die "test files holding no test: ${empty//$'\n'/ }; put their tests back, or take them out of" \
    "scripts/lib/script-tests.sh and remove them; $consequence"
}

# Prints, one per line, the test files a TAP report (on standard input) shows holding no test: Node reports such a
# file as one passing test named after the file.
test_files_without_test() {
  sed -nE 's/^ok [0-9]+ - ([^ ]*\.test\.mjs)$/\1/p'
}
