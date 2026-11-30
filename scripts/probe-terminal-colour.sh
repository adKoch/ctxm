#!/usr/bin/env bash
# Shows where ctxm paints: runs the built ctxm with the given arguments on a terminal of its own, there again with
# NO_COLOR=1 and with an empty NO_COLOR, and through a pipe. It prints what each run showed, control characters made
# visible (`cat -v`: ESC is ^[), with the run's exit code and its number of colour sequences.
# A probe, not a check: a saved test reads ctxm through a pipe, where ctxm never paints.
# It fails when a run that may show no colour (NO_COLOR=1, a pipe) shows one (ADR-014), and, without arguments, when
# the terminal run shows none: then no terminal was given and nothing is judged. How much a terminal shows depends on
# the command, and is only printed.
# The terminal is util-linux's `script`, the dev shell's, by the path in CTXM_SCRIPT. Every run starts one command,
# written word by word to a file of the run, so no argument or path is read as shell text; `script` itself is started
# with no variable but the dev shell's bash as its SHELL. Each run's home is empty and its own, in the run's folder
# under .cache/probe-terminal-colour/, removed at the end.
# `script` starts ctxm in a session of its own, outside the run's process group (scripts/lib/budget.sh): a stop
# reaches ctxm through `script`, which ends it on a TERM, or by the terminal's hangup when `script` is killed.
# Usage: scripts/probe-terminal-colour.sh [ctxm arguments]   (docs/scripts.md, Probe tools)
#        Without arguments: `status`, refused in a folder ctxm does not manage, so a red `error:`.
# CTXM_BINARY names the ctxm (default target/debug/ctxm; scripts/build.sh makes it); a relative path is read from the
# repository's root.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/probe-runs.sh
source "$REPO_ROOT/scripts/lib/probe-runs.sh"
# Its store_path_pattern and quoted: one pattern for the flake's `script`, one way to print a path from outside. They
# live in the judging half of scripts/check-default-shell.sh, which sets nothing that needs that check's variables.
# shellcheck source=lib/default-shell-closures.sh
source "$REPO_ROOT/scripts/lib/default-shell-closures.sh"

readonly COLOUR_SEQUENCE=$'\e\\[[0-9;]*m'
# What `script` gives its shell: read the run's command, word by word, and start it, as the pipe run does.
# shellcheck disable=SC2016 # expanded by that shell, not here
readonly START_COMMAND='mapfile -d "" -t command <"$CTXM_PROBE_COMMAND" && exec "${command[@]}"'
# The dev shell's env, which empties each run's environment, and its bash, the shell `script` starts.
ENV_PROGRAM="$(command -v env)"
SHELL_PROGRAM="$(command -v bash)"
readonly ENV_PROGRAM SHELL_PROGRAM
PROBED=""
ARGUMENTS=(status)
# Set while the arguments are the default ones, whose terminal run must paint: the control that a terminal was given.
CONTROLLED=1
# The home of the run being shown and how many were made; the colour sequences the last run and the first showed.
RUN_HOME=""
HOMES=0
COLOURS=0
TERMINAL_COLOURS=0
# The labels of the runs that showed colour where none may show.
PAINTED=()

main() {
  if (($# > 0)); then
    ARGUMENTS=("$@")
    CONTROLLED=""
  fi
  require_flake_script
  require_probed_ctxm
  remove_run_folder_at_exit
  make_run_folder
  show_run "on a terminal" on_terminal
  TERMINAL_COLOURS=$COLOURS
  show_plain_run "on a terminal with NO_COLOR=1" on_terminal NO_COLOR=1
  show_run "on a terminal with an empty NO_COLOR (colour stays on)" on_terminal NO_COLOR=
  show_plain_run "through a pipe" through_pipe
  refuse_unpainted_control
  refuse_painted_plain_runs
}

# `script` is started by the path the dev shell gives and no other: the pattern is the one
# scripts/check-default-shell.sh holds the shell to. It is taken apart from the match, which an empty pattern passes.
require_flake_script() {
  local pattern
  pattern="$(store_path_pattern CTXM_SCRIPT)" || die "no store path pattern for CTXM_SCRIPT; update this probe"
  [[ "${CTXM_SCRIPT:-}" =~ $pattern ]] \
    || die "CTXM_SCRIPT is not the flake's script; unset it and CTXM_DEVSHELL, so the dev shell is entered"
}

require_probed_ctxm() {
  PROBED="${CTXM_BINARY:-target/debug/ctxm}"
  [[ "$PROBED" == /* ]] || PROBED="$REPO_ROOT/$PROBED"
  [[ -x "$PROBED" ]] || die "no ctxm to probe at $(quoted "$PROBED"); run scripts/build.sh, or set CTXM_BINARY"
}

# Runs ctxm in a new home of its own, with the variables given, then prints the run's heading and what it showed.
# Usage: show_run <label> <on_terminal|through_pipe> [NAME=value ...]
show_run() {
  local label=$1 start=$2 status=0
  make_home
  write_command "${@:3}"
  "$start" >"$RUN_DIR/shown" || status=$?
  count_colour_sequences
  printf '== %s: exit %s, %s colour sequence(s)\n' "$label" "$status" "$COLOURS"
  sed 's/\r$//' "$RUN_DIR/shown" | cat -v
}

# A run where no colour may show: one that shows some is kept for the end, after every run was shown.
# Usage: as show_run
show_plain_run() {
  show_run "$@"
  if ((COLOURS > 0)); then
    PAINTED+=("$1")
  fi
}

# Sets RUN_HOME to a new, empty home in the run's folder.
make_home() {
  HOMES=$((HOMES + 1))
  RUN_HOME="$RUN_DIR/home-$HOMES"
  mkdir "$RUN_HOME"
}

# Writes the run's command to $RUN_DIR/command, each word ended by a NUL: the dev shell's env emptying the
# environment, the run's home and the variables given, then ctxm and its arguments.
# Usage: write_command [NAME=value ...]
write_command() {
  printf '%s\0' "$ENV_PROGRAM" --ignore-environment HOME="$RUN_HOME" "$@" "$PROBED" "${ARGUMENTS[@]}" \
    >"$RUN_DIR/command"
}

# A terminal shows both streams, so both are the terminal here. `script` passes ctxm's exit code on.
on_terminal() {
  (cd "$RUN_HOME" && env --ignore-environment SHELL="$SHELL_PROGRAM" CTXM_PROBE_COMMAND="$RUN_DIR/command" \
    "$CTXM_SCRIPT" --quiet --return --command "$START_COMMAND" /dev/null)
}

# Both streams are one pipe; the exit code is ctxm's (pipefail, lib/common.sh).
through_pipe() {
  local command
  mapfile -d "" -t command <"$RUN_DIR/command"
  (cd "$RUN_HOME" && "${command[@]}" 2>&1 | cat)
}

# Sets COLOURS to their number in what the last run showed. grep answers 1 when it finds none, which is an answer
# here; above 1 it could not read, which is none.
count_colour_sequences() {
  local status=0
  grep --only-matching --text "$COLOUR_SEQUENCE" "$RUN_DIR/shown" >"$RUN_DIR/colours" || status=$?
  ((status < 2)) || die "grep could not read what the run showed (status $status); nothing was judged"
  COLOURS=$(wc -l <"$RUN_DIR/colours")
}

refuse_unpainted_control() {
  if [[ -n "$CONTROLLED" ]] && ((TERMINAL_COLOURS == 0)); then
    die "ctxm status showed no colour on a terminal: script gave it none, or its error is no longer painted;" \
      "nothing was judged"
  fi
}

refuse_painted_plain_runs() {
  local joined
  ((${#PAINTED[@]} == 0)) && return
  joined="$(printf '%s; ' "${PAINTED[@]}")"
  die "colour where none may show: ${joined%; }"
}

main "$@"
