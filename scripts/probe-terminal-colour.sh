#!/usr/bin/env bash
# Shows where ctxm paints: runs the built ctxm with the given arguments on a terminal of its own, there again with
# NO_COLOR=1 and with an empty NO_COLOR, and through a pipe. It prints what each run showed, control characters made
# visible (`cat -v`: ESC is ^[), with the run's exit code and its number of colour sequences.
# A probe, not a check: a saved test reads ctxm through a pipe, where ctxm never paints.
# It fails when a run that may show no colour (NO_COLOR=1, a pipe) shows one (ADR-014). How much a terminal shows
# depends on the command, and is only printed.
# The terminal is util-linux's `script`, the dev shell's, by the path in CTXM_SCRIPT. Each run is started in a home
# of its own, with no variable of the caller's; the homes are in the run's folder under
# .cache/probe-terminal-colour/, removed at the end.
# Usage: scripts/probe-terminal-colour.sh [ctxm arguments]   (docs/scripts.md, Probe tools)
#        Without arguments: `status`, refused in a folder ctxm does not manage, so a red `error:`.
# CTXM_BINARY names the ctxm (default target/debug/ctxm; scripts/build.sh makes it).
# CTXM_PROBE_HOME names a home to start each run from (a library, a project in it): every run gets a copy of it and
# is started inside the copy, so the named home is never written and a project in it is given as `-C project`.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/probe-runs.sh
source "$REPO_ROOT/scripts/lib/probe-runs.sh"
# Its store_path_pattern and quoted: one pattern for the flake's `script`, one way to print a path from outside.
# shellcheck source=lib/default-shell-closures.sh
source "$REPO_ROOT/scripts/lib/default-shell-closures.sh"

readonly DEFAULT_ARGUMENTS=(status)
readonly COLOUR_SEQUENCE=$'\e\\[[0-9;]*m'
PROBED=""
ARGUMENTS=("${DEFAULT_ARGUMENTS[@]}")
# The home of the run being shown, and how many were made.
RUN_HOME=""
HOMES=0
# The labels of the runs that showed colour where none may show.
PAINTED=()

main() {
  if (($# > 0)); then
    ARGUMENTS=("$@")
  fi
  require_flake_script
  require_probed_ctxm
  require_home_to_copy
  remove_run_folder_at_exit
  make_run_folder
  show_run "on a terminal" on_terminal
  show_plain_run "on a terminal with NO_COLOR=1" on_terminal NO_COLOR=1
  show_run "on a terminal with an empty NO_COLOR (colour stays on)" on_terminal NO_COLOR=
  show_plain_run "through a pipe" through_pipe
  refuse_painted_plain_runs
}

# `script` is started by the path the dev shell gives and no other: the pattern is the one
# scripts/check-default-shell.sh holds the shell to.
require_flake_script() {
  [[ "${CTXM_SCRIPT:-}" =~ $(store_path_pattern CTXM_SCRIPT) ]] \
    || die "CTXM_SCRIPT is not the flake's script; unset it and CTXM_DEVSHELL, so the dev shell is entered"
}

require_probed_ctxm() {
  PROBED="${CTXM_BINARY:-target/debug/ctxm}"
  [[ "$PROBED" == /* ]] || PROBED="$REPO_ROOT/$PROBED"
  [[ -x "$PROBED" ]] || die "no ctxm to probe at $(quoted "$PROBED"); run scripts/build.sh, or set CTXM_BINARY"
}

require_home_to_copy() {
  [[ -z "${CTXM_PROBE_HOME:-}" || -d "$CTXM_PROBE_HOME" ]] \
    || die "CTXM_PROBE_HOME is not a folder: $(quoted "$CTXM_PROBE_HOME"); name a home to copy, or unset it"
}

# Runs ctxm in a home of its own, then prints the run's heading and what it showed.
# Usage: show_run <label> <on_terminal|through_pipe> [NAME=value ...]
show_run() {
  local label=$1 status=0
  make_home
  "${@:2}" >"$RUN_DIR/shown" || status=$?
  printf '== %s: exit %s, %s colour sequence(s)\n' "$label" "$status" "$(count_colour_sequences)"
  sed 's/\r$//' "$RUN_DIR/shown" | cat -v
}

# A run where no colour may show: one that shows some is kept for the end, after every run was shown.
# Usage: as show_run
show_plain_run() {
  show_run "$@"
  if (($(count_colour_sequences) > 0)); then
    PAINTED+=("$1")
  fi
}

# Counts them in what the last run showed. grep answers 1 when it finds none, which is an answer here.
count_colour_sequences() {
  { grep --only-matching --text "$COLOUR_SEQUENCE" "$RUN_DIR/shown" || (($? == 1)); } | wc -l
}

# A terminal shows both streams, so both are the terminal here. `script` passes ctxm's exit code on.
# Usage: on_terminal [NAME=value ...]
on_terminal() {
  (cd "$RUN_HOME" && "$CTXM_SCRIPT" --quiet --return /dev/null -- \
    env --ignore-environment HOME="$RUN_HOME" "$@" "$PROBED" "${ARGUMENTS[@]}")
}

# Both streams are one pipe; the exit code is ctxm's (pipefail, lib/common.sh).
# Usage: through_pipe [NAME=value ...]
through_pipe() {
  (cd "$RUN_HOME" && env --ignore-environment HOME="$RUN_HOME" "$@" "$PROBED" "${ARGUMENTS[@]}" 2>&1 | cat)
}

# Sets RUN_HOME to a new home in the run's folder: empty, or holding a copy of what the home CTXM_PROBE_HOME names
# holds. The named home's content is copied, not its name: a link to a home would give a link.
make_home() {
  HOMES=$((HOMES + 1))
  RUN_HOME="$RUN_DIR/home-$HOMES"
  mkdir "$RUN_HOME"
  if [[ -n "${CTXM_PROBE_HOME:-}" ]]; then
    cp --archive "$CTXM_PROBE_HOME/." "$RUN_HOME/"
  fi
}

refuse_painted_plain_runs() {
  local joined
  ((${#PAINTED[@]} == 0)) && return
  joined="$(printf '%s; ' "${PAINTED[@]}")"
  die "colour where none may show: ${joined%; }"
}

main "$@"
