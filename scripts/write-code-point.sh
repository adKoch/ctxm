#!/usr/bin/env bash
# Writes one character, given by its code point, at the start of a line of a file of the checkout. An agent's tool
# input turns a `\uXXXX` it writes into the character before any script reads it, so a script that is to hold a
# character it must not show raw (a bidirectional control, a zero-width space) gets the code point as plain hex here.
# Usage: scripts/write-code-point.sh <file> <line> <code point>   (docs/scripts.md, Writing a code point)
#   <file>        a path from the repository's root of a file that exists there: no `..`, not absolute, and no
#                 symlink that leaves the checkout (the file is the one the path finally names)
#   <line>        a line of the file, from 1; the character goes before that line's first character
#   <code point>  1 to 6 hex digits, with or without `U+`: a Unicode scalar value (not U+D800-U+DFFF, not above
#                 U+10FFFF)
# Nothing given on the command line is read as shell text, and no program is started with it, so a path holding `=`
# or starting with `-` is only a path. The new content is made in a file beside the target and moved over it, so a
# refusal or an interruption leaves the target as it was; its mode stays.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

# The file being made beside the target; the exit trap removes it if it is still there.
NEW_FILE=""
readonly HIGHEST_SCALAR=$((0x10FFFF))
readonly FIRST_SURROGATE=$((0xD800))
readonly LAST_SURROGATE=$((0xDFFF))

main() {
  (($# == 3)) || die "usage: scripts/write-code-point.sh <file> <line> <code point>; $# arguments given"
  local target code_point
  target="$(resolve_target "$1")"
  require_line_of "$target" "$2"
  code_point="$(read_scalar_value "$3")"
  insert_character "$target" "$2" "$code_point"
}

# Prints the real path of the file a repository path names, or ends with one `error:` line when the path is not
# relative, climbs with `..`, or names no file inside the checkout once its links are followed.
resolve_target() {
  local path=$1 root real
  [[ -n "$path" && "$path" != /* ]] \
    || die "$(printf '%q' "$path") is not a path from the repository's root; give a relative one"
  [[ "/$path/" != *"/../"* ]] || die "$(printf '%q' "$path") holds a '..'; give the path from the repository's root"
  root="$(realpath -e -- "$REPO_ROOT")"
  real="$(realpath -e -- "$root/$path" 2>/dev/null)" \
    || die "$(printf '%q' "$path") is no file of the checkout; give an existing one"
  [[ -f "$real" && "$real" == "$root"/* ]] \
    || die "$(printf '%q' "$path") is not a file inside the checkout; links may not leave it"
  printf '%s\n' "$real"
}

# The file has the line when it has at least that many (a last line without its newline counts).
# Usage: require_line_of <real file> <line>
require_line_of() {
  local lines
  [[ "$2" =~ ^[1-9][0-9]{0,8}$ ]] || die "the line '${2:0:20}' is not a line number from 1; give a whole number"
  lines="$(grep -c '' -- "$1")" || true
  (($2 <= lines)) || die "line $2 is past the end: the file has $lines; give a line from 1 to $lines"
}

# Prints the code point as a decimal number, or ends with one `error:` line when it is no Unicode scalar value.
read_scalar_value() {
  local hex=${1#[Uu]+} value
  [[ "$hex" =~ ^[0-9A-Fa-f]{1,6}$ ]] \
    || die "the code point '${1:0:20}' is not 1 to 6 hex digits; write it as 202E or U+202E"
  value=$((16#$hex))
  if ((value > HIGHEST_SCALAR || (value >= FIRST_SURROGATE && value <= LAST_SURROGATE))); then
    die "U+$hex is no Unicode scalar value (a surrogate, or above U+10FFFF); give another"
  fi
  printf '%s\n' "$value"
}

# Usage: insert_character <real file> <line> <code point, decimal>
insert_character() {
  local file=$1 line=$2 offset
  offset="$(head -n $((line - 1)) -- "$file" | wc -c)"
  NEW_FILE="$(mktemp "$(dirname -- "$file")/.write-code-point.XXXXXX")"
  trap 'rm -f -- "$NEW_FILE"' EXIT
  {
    head -c "$offset" -- "$file"
    print_utf8 "$3"
    tail -c "+$((offset + 1))" -- "$file"
  } >"$NEW_FILE"
  chmod --reference="$file" -- "$NEW_FILE"
  mv -- "$NEW_FILE" "$file"
}

# Prints the character's UTF-8 bytes. The format holds only octal escapes made here from numbers.
print_utf8() {
  local value=$1 byte
  for byte in $(utf8_bytes "$value"); do
    # shellcheck disable=SC2059 # the format is a backslash and three octal digits made above
    printf "$(printf '\\%03o' "$byte")"
  done
}

# Prints the UTF-8 bytes of a scalar value as decimal numbers, one per word.
utf8_bytes() {
  local value=$1
  if ((value < 0x80)); then
    echo "$value"
  elif ((value < 0x800)); then
    echo $((0xC0 | value >> 6)) $((0x80 | value & 0x3F))
  elif ((value < 0x10000)); then
    echo $((0xE0 | value >> 12)) $((0x80 | value >> 6 & 0x3F)) $((0x80 | value & 0x3F))
  else
    echo $((0xF0 | value >> 18)) $((0x80 | value >> 12 & 0x3F)) $((0x80 | value >> 6 & 0x3F)) $((0x80 | value & 0x3F))
  fi
}

main "$@"
