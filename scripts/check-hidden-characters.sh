#!/usr/bin/env bash
# Fails when a raw bidirectional-control or zero-width character sits in a checked place of the working tree:
# U+202A-U+202E, U+2066-U+2069, U+200B-U+200F and U+FEFF. Such a character changes what a reader sees of code or a
# page without changing what runs (a "Trojan Source" text). A test, a fixture or a page that needs one writes it with
# an escape sequence in its language (or the escape's text), never raw. The one exception: tests/vectors/ holds golden
# merge cases whose subject is the byte order mark (U+FEFF), so a BOM may sit there. Names each file and line, never
# the line itself. It reads every file there, tracked or not, binary ones too: a stray file fails it, as it would land
# with the next commit. Not the archive's agent scratch folders agents/<role>/tmp-task/: git ignores them, so nothing
# there lands, and the old tester kept hostile inputs (and unreadable files) there; they are not even read.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

readonly CHECKED_PLACES=(
  scripts crates web/src web/stub web/tests web/scripts tests nix flake.nix wiki docs agents records
)
# The files beside the folders (the web UI's vite.config.ts, index.html and package files; the workspace's
# Cargo.toml), as patterns; none of them is required to exist.
readonly CHECKED_FILES_PATTERN='web/*.ts web/*.json web/index.html Cargo.toml'
readonly VECTORS_FOLDER=tests/vectors/
readonly AGENTS_FOLDER=agents
# The archive's agent scratch folders, one level below agents/ (.gitignore: /agents/*/tmp-task/), as find paths.
readonly AGENTS_SCRATCH_PATH='agents/*/tmp-task'
readonly BELOW_AGENTS_SCRATCH_LEVEL='agents/*/*/*'
# The characters as UTF-8 bytes, matched byte by byte (LC_ALL=C), so it holds on any host locale.
readonly HIDDEN_BYTES='\xE2\x80[\x8B-\x8F\xAA-\xAE]|\xE2\x81[\xA6-\xA9]|\xEF\xBB\xBF'
readonly BYTE_ORDER_MARK=$'\xEF\xBB\xBF'

main() {
  local matches found
  require_places_present
  matches="$(find_hidden_characters)"
  found="$(list_refused_places "$matches" | LC_ALL=C sort -u)"
  [[ -z "$found" ]] || refuse_hidden_characters "$found"
  printf 'no raw hidden character in %s %s\n' "${CHECKED_PLACES[*]}" "$CHECKED_FILES_PATTERN"
}

require_places_present() {
  local place
  for place in "${CHECKED_PLACES[@]}"; do
    [[ -e "$REPO_ROOT/$place" ]] || die "$place is missing, so it cannot be checked; restore it or update this check"
  done
}

# Prints `<file>:<line>:<the matched characters>` for each match. A grep error (status 2: an unreadable file or
# folder) ends the script, as does a folder of agents/ that cannot be listed; no match is no output. Runs in a
# subshell of its own, so its `cd` stays inside.
find_hidden_characters() (
  local status=0 places
  cd "$REPO_ROOT" || die "the repository root cannot be entered"
  mapfile -d '' places < <(list_checked_places)
  wait "$!" || die "the checked places cannot be listed (its message is above)"
  LC_ALL=C grep -rnaoP "$HIDDEN_BYTES" "${places[@]}" || status=$?
  ((status < 2)) || die "grep failed while reading the checked places (status $status; its message is above)"
)

# The checked places, relative to the repository root and NUL-separated: each one but agents/, the files
# of the pattern that exist, then the files of agents/. Its status is that of listing agents/.
list_checked_places() {
  local place file
  for place in "${CHECKED_PLACES[@]}"; do
    [[ "$place" == "$AGENTS_FOLDER" ]] || printf '%s\0' "$place"
  done
  for file in $CHECKED_FILES_PATTERN; do
    [[ -f "$file" ]] && printf '%s\0' "$file"
  done
  list_agents_files
}

# Every file of agents/ outside its agent scratch folders, NUL-separated; a folder it cannot read fails it. A
# symlinked agents/ is followed (-H), as grep follows a symlinked place.
list_agents_files() {
  LC_ALL=C find -H "$AGENTS_FOLDER" \
    \( -type d -path "$AGENTS_SCRATCH_PATH" ! -path "$BELOW_AGENTS_SCRATCH_LEVEL" \) -prune -o -type f -print0
}

# Prints `<file>:<line>` (escaped) for each match that is not an allowed mark: the characters themselves are read
# here and never printed.
list_refused_places() {
  local match
  while IFS= read -r match; do
    [[ -z "$match" ]] && continue
    is_allowed_mark "${match%%:*}" "${match##*:}" || printf '%q\n' "${match%:*}"
  done <<<"$1"
}

# Usage: is_allowed_mark <file> <the matched characters>
is_allowed_mark() {
  [[ "$1" == "$VECTORS_FOLDER"* && "$2" == "$BYTE_ORDER_MARK" ]]
}

refuse_hidden_characters() {
  printf '%s\n' "$1" >&2
  die "a raw bidirectional or zero-width character is in a checked file (file:line above); remove it, or write it" \
    "as an escape"
}

main "$@"
