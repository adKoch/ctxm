# shellcheck shell=bash
# What the probe tools (scripts/probe-*.sh) share: a folder of the run's own in the cache, where a probe puts every
# home, project and log it makes, so two runs at once share none of them and nothing is written outside .cache/.
# What a probe keeps beside its run folders (the 0.7 probe's build folder) two runs at once share, so it must bear
# that. Sourced after common.sh. Adding a probe tool: wiki/pages/development/scripts/probe-tools.md.

# Set by make_run_folder: the run's folder, and its path from the repository's root for a message.
RUN_DIR=""
SHOWN_RUN_DIR=""
# A probe whose last lines name a file of the run's folder sets this, and the folder stays until it is deleted.
KEEP_RUN_DIR=""

# Called before make_run_folder. A run stopped in the middle (its budget, Ctrl-C) leaves its folder: the stop's TERM
# comes to a group that `timeout 0` leads (scripts/lib/budget.sh), and then bash ends without running the trap.
remove_run_folder_at_exit() {
  trap remove_run_folder_unless_kept EXIT
}

remove_run_folder_unless_kept() {
  if [[ -n "$RUN_DIR" && -z "$KEEP_RUN_DIR" ]]; then
    rm -rf "$RUN_DIR"
  fi
}

# Sets RUN_DIR to a new folder .cache/<the script's name>/run.<random>/ and SHOWN_RUN_DIR to it.
make_run_folder() {
  local runs
  runs="$CACHE_DIR/$(basename "$0" .sh)"
  mkdir -p "$runs"
  RUN_DIR="$(mktemp -d "$runs/run.XXXXXX")"
  # shellcheck disable=SC2034 # read by the probe that sources this file
  SHOWN_RUN_DIR="${RUN_DIR#"$REPO_ROOT"/}"
}
