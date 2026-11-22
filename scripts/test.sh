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
# only when scripts/ holds the named test files and no other.
main() {
  require_tests_as_named "no test was run" scripts "${SCRIPT_TESTS[@]}"
  if has_rust_workspace; then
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
# The run is printed as it goes; its TAP report, in a file, is then read for a test file that held no test.
test_scripts() {
  make_tap_report
  (cd "$REPO_ROOT" && node --test --test-reporter=spec --test-reporter-destination=stdout \
    --test-reporter=tap --test-reporter-destination="$TAP_REPORT" -- "${SCRIPT_TESTS[@]}")
  if print_test_files_without_test <"$TAP_REPORT" >&2; then
    die "a test file of the scripts (above) holds no test"
  fi
}

# A file of this run in the cache, removed when the script ends, however it ends.
make_tap_report() {
  mkdir -p "$CACHE_DIR/test"
  TAP_REPORT="$(mktemp "$CACHE_DIR/test/script-tests.XXXXXX")"
  trap 'rm -f "$TAP_REPORT"' EXIT
}

main "$@"
