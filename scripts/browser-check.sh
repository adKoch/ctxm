#!/usr/bin/env bash
# Runs the real-browser check: drives the web UI of `ctxm serve` in the flake's Chromium (the `browser` shell's
# CTXM_CHROMIUM), never a browser of the host's. First the guards' own tests, then the kill check (a real browser must
# end when the process that started it is KILLed), then the drivers of scripts/browser/.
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
# The folder of the guards' tests, from the repository's root.
readonly GUARD_TESTS_DIR=scripts/browser/tests

# The guards keep the browser on its pipe and in its throwaway folders; a check whose guards fail, or whose guards'
# tests are missing, not named in scripts/lib/script-tests.sh or run nothing, starts no browser.
require_working_guards() {
  local output
  require_tests_as_named "no browser was started" "$GUARD_TESTS_DIR" "${BROWSER_GUARD_TESTS[@]}"
  if ! output="$(run_guard_tests "${BROWSER_GUARD_TESTS[@]##*/}")"; then
    printf '%s\n' "$output" >&2
    die "the browser check's guards fail their tests (above); no browser was started"
  fi
  require_tests_in_each_file "no browser was started" <<<"$output"
}

# Node reads each name as a pattern, so a checkout path holding `[`, `*` or `{` would match nothing: the files are
# named from inside their folder, by names this project chose.
run_guard_tests() {
  (cd "$REPO_ROOT/$GUARD_TESTS_DIR" && node --test --test-reporter=tap -- "$@" 2>&1)
}

require_working_guards
exec node "$BROWSER_DIR/check.mjs" "$@"
