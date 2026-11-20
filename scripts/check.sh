#!/usr/bin/env bash
# Runs the minimal tier (CLAUDE.md, Verification) within its time budget (.claude/rules/nix.md rule 7): build, lint,
# unit tests (Rust and web UI), wiki check, API contract check, third-party notices check.
# Each step's log goes to .cache/check/<step>.log; the summary lists each step's result, its time and the time it was
# allowed. A step is allowed its own budget (CTXM_STEP_BUDGET_SECONDS, default: the run's) or what is left of the
# run's (CTXM_BUDGET_SECONDS), whichever is less; the run ends at the step that uses up the run's budget.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"

readonly LOG_DIR="$CACHE_DIR/check"
readonly STEPS=(build lint test check-wiki check-api check-notices)
readonly STEP_BUDGET_VARIABLE=CTXM_STEP_BUDGET_SECONDS
RUN_BUDGET="$(budget_seconds "$BUDGET_VARIABLE" "$DEFAULT_BUDGET_SECONDS")"
STEP_BUDGET="$(budget_seconds "$STEP_BUDGET_VARIABLE" "$RUN_BUDGET")"
readonly RUN_BUDGET STEP_BUDGET
failed=0

run_step() {
  local step=$1 log="$LOG_DIR/$1.log" allowed started=$SECONDS status=0 timing
  allowed="$(seconds_allowed)"
  ((allowed > 0)) || stop_run_before "$step"
  run_within_budget "$allowed" "$REPO_ROOT/scripts/$step.sh" >"$log" 2>&1 || status=$?
  timing="$((SECONDS - started))s of ${allowed}s"
  case "$status" in
    0) print_step "$step" ok "$timing" ;;
    "$OVER_BUDGET") report_stopped_step "$step" "$timing (${log#"$REPO_ROOT"/})" ;;
    *) report_failed_step "$step" "$timing (${log#"$REPO_ROOT"/})" ;;
  esac
}

# SECONDS counts from the start of this shell, so it is the time the run has used. A step never gets more than the
# run has left, so the run's budget needs no watch of its own.
seconds_allowed() {
  local left=$((RUN_BUDGET - SECONDS))
  printf '%s\n' "$((left < STEP_BUDGET ? left : STEP_BUDGET))"
}

stop_run_before() {
  printf '%-14s not run\n' "$1"
  stop_run
}

print_step() {
  printf '%-14s %-8s %s\n' "$@"
}

# A stop that used up the run's budget ends the run; a stop over the step's own budget is one failed step.
report_stopped_step() {
  print_step "$1" STOPPED "$2"
  ((SECONDS < RUN_BUDGET)) || stop_run
  printf 'error: %s\n' "$(stop_message "step $1" "$STEP_BUDGET" "$STEP_BUDGET_VARIABLE")" >&2
  failed=$((failed + 1))
}

report_failed_step() {
  print_step "$1" FAILED "$2"
  failed=$((failed + 1))
}

stop_run() {
  die "$(stop_message scripts/check.sh "$RUN_BUDGET" "$BUDGET_VARIABLE")"
}

mkdir -p "$LOG_DIR"
for step in "${STEPS[@]}"; do run_step "$step"; done
print_step total '' "${SECONDS}s of ${RUN_BUDGET}s"
((failed == 0)) || die "$failed step(s) failed"
