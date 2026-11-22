#!/usr/bin/env bash
# Runs the unit tests and golden vectors of the Rust workspace, the tests of scripts/ (node --test on the files
# scripts/lib/script-tests.sh names), then the web UI's unit and component tests (Vitest).
# Usage: scripts/test.sh [cargo test args]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
# shellcheck source=lib/script-tests.sh
source "$REPO_ROOT/scripts/lib/script-tests.sh"

# A moved, renamed, deleted or unnamed test file must not drop a test of the scripts unnoticed, so the run starts
# only when scripts/ holds the named test files and no other. The server's tests need the built web UI.
main() {
  require_tests_as_named "no test was run" scripts "${SCRIPT_TESTS[@]}"
  if has_rust_workspace; then
    require_built_web_ui_if_any "no test was run"
    (cd "$REPO_ROOT" && cargo test --workspace "$@")
  else
    printf 'skip: no Cargo.toml yet\n'
  fi
  test_scripts
  if has_web; then
    web_test
  fi
}

# Node reads each name as a pattern: the files are named from the repository's root, by names this project chose.
# The run is printed as it goes; its TAP report, in a file of the cache, is then read for a test file that held no
# test. The file is removed when this script ends; a stop in the middle can leave it (script-budgets/limits.md).
test_scripts() {
  remove_tap_report_at_exit
  make_tap_report
  (cd "$REPO_ROOT" && node --test --test-reporter=spec --test-reporter-destination=stdout \
    --test-reporter=tap --test-reporter-destination="$TAP_REPORT" -- "${SCRIPT_TESTS[@]}")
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
