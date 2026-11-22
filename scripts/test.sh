#!/usr/bin/env bash
# Runs the unit tests and golden vectors of the Rust workspace, the tests of the scripts' Node modules (node --test),
# then the web UI's unit and component tests (Vitest).
# Usage: scripts/test.sh [cargo test args]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/web.sh
source "$REPO_ROOT/scripts/lib/web.sh"
# shellcheck source=lib/script-tests.sh
source "$REPO_ROOT/scripts/lib/script-tests.sh"

# A moved, renamed or deleted test file must not drop the scripts' boundary tests unnoticed, so the run starts only
# when every named one is there.
main() {
  require_test_files "no test was run" "${SCRIPT_TESTS[@]}"
  if has_rust_workspace; then
    (cd "$REPO_ROOT" && cargo test --workspace "$@")
  else
    printf 'skip: no Cargo.toml yet\n'
  fi
  test_script_modules
  if has_web; then
    web_test
  fi
}

# The named files and any found that are not named yet.
test_script_modules() {
  local files
  mapfile -t files < <(cd "$REPO_ROOT" && find scripts -path '*/tests/*.test.mjs' -type f | sort)
  (cd "$REPO_ROOT" && node --test "${files[@]}")
}

main "$@"
