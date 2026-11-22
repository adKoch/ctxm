#!/usr/bin/env bash
# Fails when a raw bidirectional-control or zero-width character is committed under scripts/, crates/, web/src/ or
# tests/: U+202A-U+202E, U+2066-U+2069, U+200B-U+200F and U+FEFF. Such a character changes what a reader sees of
# code without changing what runs (a "Trojan Source" text). A test or a fixture that needs one writes it with an
# escape sequence in its language, never raw. The one exception: tests/vectors/ holds golden merge cases whose
# subject is the byte order mark (U+FEFF), so a BOM may sit there. Names each file and line, never the line itself.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

readonly CHECKED_FOLDERS=(scripts crates web/src tests)
readonly VECTORS_FOLDER=tests/vectors/
# The characters as UTF-8 bytes, matched byte by byte (LC_ALL=C), so it holds on any host locale.
readonly HIDDEN_BYTES='\xE2\x80[\x8B-\x8F\xAA-\xAE]|\xE2\x81[\xA6-\xA9]|\xEF\xBB\xBF'
readonly BYTE_ORDER_MARK=$'\xEF\xBB\xBF'

main() {
  local matches found
  require_folders_present
  matches="$(find_hidden_characters)"
  found="$(list_refused_places "$matches" | LC_ALL=C sort)"
  [[ -z "$found" ]] || report_hidden_characters "$found"
  printf 'no raw hidden character under %s\n' "${CHECKED_FOLDERS[*]}"
}

require_folders_present() {
  local folder
  for folder in "${CHECKED_FOLDERS[@]}"; do
    [[ -d "$REPO_ROOT/$folder" ]] || die "$folder is missing, so it cannot be checked; restore it or update this check"
  done
}

# Prints `<file>:<line>:<the matched characters>` for each match. A grep error (status 2: an unreadable file or
# folder) ends the script; no match is no output.
find_hidden_characters() {
  local status=0
  (cd "$REPO_ROOT" && LC_ALL=C grep -rnaoP "$HIDDEN_BYTES" "${CHECKED_FOLDERS[@]}") || status=$?
  ((status < 2)) || die "grep failed while reading ${CHECKED_FOLDERS[*]} (status $status; its message is above)"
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

report_hidden_characters() {
  printf '%s\n' "$1" >&2
  die "a raw bidirectional or zero-width character is committed (file:line above); remove it, or write it as an escape"
}

main "$@"
