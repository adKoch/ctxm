#!/usr/bin/env bash
# Runs the real-browser check: drives the web UI of `ctxm serve` in the flake's Chromium (the `browser` shell's
# CTXM_CHROMIUM), never a browser of the host's. First the guards' own tests, then the drivers of scripts/browser/.
# Usage: scripts/browser-check.sh [driver ...]   (docs/scripts.md; the drivers: scripts/browser/drivers/index.mjs)
# CTXM_BINARY names the ctxm to check (default target/debug/ctxm; scripts/build.sh makes it).
# Logs, screenshots and fixtures go to .cache/browser-check/<run>/, a folder per run.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_named_shell browser "$@"
ensure_budget "$@"
# shellcheck source=lib/script-tests.sh
source "$REPO_ROOT/scripts/lib/script-tests.sh"

readonly BROWSER_DIR="$REPO_ROOT/scripts/browser"
readonly GUARD_TESTS="$BROWSER_DIR/tests"

# The guards keep the browser on loopback and in its throwaway folders; a check whose guards fail, or whose guards'
# tests are missing or run nothing, starts no browser. A test file there that is not named yet runs too.
require_working_guards() {
  local tests output
  require_test_files "no browser was started" "${BROWSER_GUARD_TESTS[@]}"
  tests=("$GUARD_TESTS"/*.test.mjs)
  if ! output="$(run_guard_tests "${tests[@]##*/}")"; then
    printf '%s\n' "$output" >&2
    die "the browser check's guards fail their tests (above); no browser was started"
  fi
  # Node reports a file that holds no test as one passing test named after the file.
  if grep -E '^ok [0-9]+ - [^ ]*\.test\.mjs$' <<<"$output" >&2; then
    die "a test file of the guards (above) holds no test; no browser was started"
  fi
}

# Node reads each name as a pattern, so a checkout path holding `[`, `*` or `{` would match nothing: the files are
# named from inside their folder, by names this project chose.
run_guard_tests() {
  (cd "$GUARD_TESTS" && node --test --test-reporter=tap -- "$@" 2>&1)
}

require_working_guards
exec node "$BROWSER_DIR/check.mjs" "$@"
