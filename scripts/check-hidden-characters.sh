#!/usr/bin/env bash
# Fails when a raw bidirectional-control or zero-width character sits in a checked place of the working tree:
# U+202A-U+202E, U+2066-U+2069, U+200B-U+200F and U+FEFF. Such a character changes what a reader sees of code or a
# page without changing what runs (a "Trojan Source" text). A test, a fixture or a page that needs one writes it with
# an escape sequence in its language (or the escape's text), never raw. The one exception: tests/vectors/ holds golden
# merge cases whose subject is the byte order mark (U+FEFF), so a BOM may sit there. Names each file and line, never
# the line itself. It reads every file there, tracked or not, binary ones too: a stray file fails it, as it would land
# with the next commit.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

readonly CHECKED_PLACES=(scripts crates web/src web/stub web/tests tests nix flake.nix wiki docs agents records)
# The web UI's own configuration files beside the folders (vite.config.ts); none of them is required to exist.
readonly CHECKED_WEB_FILES_PATTERN='web/*.ts'
readonly VECTORS_FOLDER=tests/vectors/
# The characters as UTF-8 bytes, matched byte by byte (LC_ALL=C), so it holds on any host locale.
readonly HIDDEN_BYTES='\xE2\x80[\x8B-\x8F\xAA-\xAE]|\xE2\x81[\xA6-\xA9]|\xEF\xBB\xBF'
readonly BYTE_ORDER_MARK=$'\xEF\xBB\xBF'

main() {
  local matches found
  require_places_present
  matches="$(find_hidden_characters)"
  found="$(list_refused_places "$matches" | LC_ALL=C sort -u)"
  [[ -z "$found" ]] || refuse_hidden_characters "$found"
  printf 'no raw hidden character in %s %s\n' "${CHECKED_PLACES[*]}" "$CHECKED_WEB_FILES_PATTERN"
}

require_places_present() {
  local place
  for place in "${CHECKED_PLACES[@]}"; do
    [[ -e "$REPO_ROOT/$place" ]] || die "$place is missing, so it cannot be checked; restore it or update this check"
  done
}

# Prints `<file>:<line>:<the matched characters>` for each match. A grep error (status 2: an unreadable file or
# folder) ends the script; no match is no output. Runs in a subshell of its own, so its `cd` stays inside.
find_hidden_characters() (
  local status=0 places
  cd "$REPO_ROOT" || die "the repository root cannot be entered"
  mapfile -t places < <(list_checked_places)
  LC_ALL=C grep -rnaoP "$HIDDEN_BYTES" "${places[@]}" || status=$?
  ((status < 2)) || die "grep failed while reading the checked places (status $status; its message is above)"
)

# The checked places, relative to the repository root, with the web UI's configuration files that exist.
list_checked_places() {
  local file
  printf '%s\n' "${CHECKED_PLACES[@]}"
  for file in $CHECKED_WEB_FILES_PATTERN; do
    [[ -f "$file" ]] && printf '%s\n' "$file"
  done
  return 0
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
