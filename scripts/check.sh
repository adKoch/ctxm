#!/usr/bin/env bash
# Runs the minimal tier (.claude/rules/verification.md): build, lint, unit tests (Rust and web UI), wiki check, API
# contract check, third-party notices check.
# Each step's log goes to .cache/check/<step>.log; the summary lists the result of each step.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"

readonly LOG_DIR="$CACHE_DIR/check"
readonly STEPS=(build lint test check-wiki check-api check-notices)
failed=0

run_step() {
  local step=$1 log="$LOG_DIR/$1.log"
  if "$REPO_ROOT/scripts/$step.sh" >"$log" 2>&1; then
    printf '%-14s ok\n' "$step"
  else
    printf '%-14s FAILED (%s)\n' "$step" "${log#"$REPO_ROOT"/}"
    failed=$((failed + 1))
  fi
}

mkdir -p "$LOG_DIR"
for step in "${STEPS[@]}"; do run_step "$step"; done
((failed == 0)) || die "$failed step(s) failed"
