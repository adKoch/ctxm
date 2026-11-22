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

main() {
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

# node --test passes on a pattern that matches no file, so the files are listed here and none is a failure: a moved
# or renamed tests folder must not drop the scripts' boundary tests unnoticed.
test_script_modules() {
  local files
  mapfile -t files < <(cd "$REPO_ROOT" && find scripts -path '*/tests/*.test.mjs' -type f | sort)
  ((${#files[@]} > 0)) || die "no test of the scripts' Node modules found (scripts/*/tests/*.test.mjs); restore them"
  (cd "$REPO_ROOT" && node --test "${files[@]}")
}

main "$@"
