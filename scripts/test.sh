#!/usr/bin/env bash
# Runs the unit tests and golden vectors of the Rust workspace, the tests of scripts/ (node --test on the files
# scripts/lib/script-tests.sh names), then the web UI's unit and component tests (Vitest); a focused form runs only
# the part it names.
# Usage: scripts/test.sh [cargo test args]                  every test; the arguments narrow cargo's part alone
#        scripts/test.sh --crate <crate> [cargo test args]  only that crate's Rust tests; with cargo's
#                                                           `--test <binary>` or `--lib`, only that test binary
#        scripts/test.sh --script <file>                    only that test file of scripts/, by its name in
#                                                           scripts/lib/script-tests.sh
# A form's word comes first (docs/scripts.md, Focused test runs). Adding a form:
# wiki/pages/development/scripts/focused-tests.md.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
# shellcheck source=lib/script-tests.sh
source "$REPO_ROOT/scripts/lib/script-tests.sh"

# The first word picks the form and the rest is the form's; any other first word, or none, is the full run.
main() {
  case "${1:-}" in
    --crate) test_crate "${@:2}" ;;
    --script) test_script_file "${@:2}" ;;
    *) test_everything "$@" ;;
  esac
}

# A moved, renamed, deleted or unnamed test file must not drop a test of the scripts unnoticed, so the run starts
# only when scripts/ holds the named test files and no other. The server's tests need the built web UI.
test_everything() {
  require_tests_as_named "no test was run" scripts "${SCRIPT_TESTS[@]}"
  if has_rust_workspace; then
    require_built_web_ui_if_any "no test was run"
    (cd "$REPO_ROOT" && cargo test --workspace "$@")
  else
    printf 'skip: no Cargo.toml yet\n'
  fi
  test_scripts "${SCRIPT_TESTS[@]}"
  if has_web; then
    web_test
  fi
}

# Cargo's own arguments after the crate's name narrow the run further: `--test <binary>` or `--lib` to one test
# binary, a word to the tests of that name. The built web UI is asked for as in the full run, whatever the crate: the
# server crate embeds it, and the end-to-end crate builds the binary that holds the server.
test_crate() {
  (($# > 0)) || refuse_form_use "--crate needs a crate's name" "--crate <crate> [cargo test args]"
  require_built_web_ui_if_any "no test was run"
  (cd "$REPO_ROOT" && cargo test --package "$1" "${@:2}")
}

# Node would run any file it is given, and passes on a name that matches none: the name must be one the list of
# scripts/lib/script-tests.sh holds, and the file must be there.
test_script_file() {
  (($# == 1)) || refuse_form_use "--script takes one test file" "--script <file>"
  require_named_test "no test was run" "$1" "${SCRIPT_TESTS[@]}"
  test_scripts "$1"
}

# A form used another way than its usage line runs nothing.
# Usage: refuse_form_use <what is wrong> <the form's usage>
refuse_form_use() {
  die "$1; run $(shown_script_path) $2; no test was run"
}

# Node reads each name as a pattern: the files are named from the repository's root, by names this project chose.
# The run is printed as it goes; its TAP report, in a file of the cache, is then read for a test file that held no
# test. The file is removed when this script ends; a stop in the middle can leave it (script-budgets/limits.md).
# Usage: test_scripts <test file> ...
test_scripts() {
  remove_tap_report_at_exit
  make_tap_report
  (cd "$REPO_ROOT" && node --test --test-reporter=spec --test-reporter-destination=stdout \
    --test-reporter=tap --test-reporter-destination="$TAP_REPORT" -- "$@")
  require_tests_in_each_file "the tests of the scripts fail" <"$TAP_REPORT"
}

remove_tap_report_at_exit() {
  trap 'rm -f ${TAP_REPORT:+"$TAP_REPORT"}' EXIT
}

# Sets TAP_REPORT to a new, empty file of this run in the cache.
make_tap_report() {
  mkdir -p "$CACHE_DIR/test"
  TAP_REPORT="$(mktemp "$CACHE_DIR/test/script-tests.XXXXXX")"
}

main "$@"
