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

readonly BROWSER_DIR="$REPO_ROOT/scripts/browser"

# The guards keep the browser on loopback and in its throwaway folders; a check whose guards fail starts no browser.
require_working_guards() {
  local output
  if ! output="$(node --test "$BROWSER_DIR/tests/*.test.mjs" 2>&1)"; then
    printf '%s\n' "$output" >&2
    die "the browser check's guards fail their tests (above); no browser was started"
  fi
}

require_working_guards
exec node "$BROWSER_DIR/check.mjs" "$@"
