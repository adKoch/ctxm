# shellcheck shell=bash
# The test files of the scripts' Node modules, each named: node --test passes on a name that matches no file, and a
# folder that lost one file still finds the others, so a file found only by a pattern could vanish unnoticed. Every
# file named here must be present; a new one is added here. Sourced after common.sh.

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
  scripts/lib/tests/script-tests.test.mjs
)

# Ends the script with one `error:` line naming the files of the list that are not in the checkout, followed by what
# that means for the caller's run; returns when all are there.
require_test_files() {
  local consequence=$1 file missing=()
  shift
  for file in "$@"; do
    [[ -f "$REPO_ROOT/$file" ]] || missing+=("$file")
  done
  ((${#missing[@]} == 0)) && return
  die "test files missing: ${missing[*]}; restore them, or change scripts/lib/script-tests.sh; $consequence"
}
