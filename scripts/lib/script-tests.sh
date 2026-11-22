# shellcheck shell=bash
# The test files of scripts/, each named: node --test passes on a name that matches no file, and a folder that lost
# one file still finds the others, so a file found only by a pattern could vanish unnoticed. Every file named here
# must be present, and every `*.test.mjs` under scripts/ must be named here: a new one is added. Sourced after
# common.sh.

# The abuse cases of the browser check's guards (wiki/pages/web-ui/checks/browser-drivers/boundary.md).
readonly BROWSER_GUARD_TESTS=(
  scripts/browser/tests/at-exit.test.mjs
  scripts/browser/tests/guards.test.mjs
  scripts/browser/tests/start.test.mjs
)
# shellcheck disable=SC2034 # read by scripts/test.sh, which sources this file
readonly SCRIPT_TESTS=(
  scripts/audit/tests/answer.test.mjs
  scripts/audit/tests/audit-answers.test.mjs
  scripts/audit/tests/audit-isolation.test.mjs
  scripts/audit/tests/audit-refusals.test.mjs
  scripts/audit/tests/escaping.test.mjs
  scripts/audit/tests/readers.test.mjs
  scripts/audit/tests/refresh-isolation.test.mjs
  scripts/audit/tests/refresh-refusals.test.mjs
  scripts/audit/tests/report.test.mjs
  scripts/audit/tests/zip-count.test.mjs
  "${BROWSER_GUARD_TESTS[@]}"
  scripts/lib/tests/budget-holder-kill.test.mjs
  scripts/lib/tests/budget-refusals.test.mjs
  scripts/lib/tests/budget-start.test.mjs
  scripts/lib/tests/budget-stop.test.mjs
  scripts/lib/tests/budget-terminal.test.mjs
  scripts/lib/tests/script-tests.test.mjs
  scripts/lib/tests/shell-entry.test.mjs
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
  local consequence=$1 folder=$2 file unnamed=()
  shift 2
  while IFS= read -r -d '' file; do
    is_among "$file" "$@" || unnamed+=("$(printf '%q' "$file")")
  done < <(cd "$REPO_ROOT" && find "$folder" -name '*.test.mjs' -print0 | sort -z)
  ((${#unnamed[@]} == 0)) && return
  die "test files not named in scripts/lib/script-tests.sh: ${unnamed[*]}; name them there; $consequence"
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

# Prints the lines of a TAP report (node --test --test-reporter=tap, on standard input) for the test files that held
# no test, and fails when there is none: Node reports such a file as one passing test named after the file.
print_test_files_without_test() {
  grep -E '^ok [0-9]+ - [^ ]*\.test\.mjs$'
}
