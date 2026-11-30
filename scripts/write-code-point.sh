#!/usr/bin/env bash
# Writes one character, given by its code point, at the start of a line of a file of the checkout. An agent's tool
# input turns a `\uXXXX` it writes into the character before any script reads it, so a script that is to hold a
# character it must not show raw (a bidirectional control, a zero-width space) gets the code point as plain hex here.
# Usage: scripts/write-code-point.sh <file> <line> <code point>   (docs/scripts.md, Writing a code point)
#   <file>        a path from the repository's root of a file that exists there: no `..`, not absolute, no control
#                 character, and no symlink that leaves the checkout (the file is the one the path finally names)
#   <line>        a line of the file, from 1; the character goes before that line's first character
#   <code point>  1 to 6 hex digits, with or without `U+`: a Unicode scalar value (not U+D800-U+DFFF, not above
#                 U+10FFFF)
# Nothing given on the command line is read as shell text, and an argument shown in a refusal goes through `escaped`
# alone. A path with a control character is refused because the shell drops a trailing newline from a found path.
# The new content is made under .cache/write-code-point/ and renamed over the target, so a refusal or a stop leaves
# the target as it was and a stop leaves at most a file in that ignored folder. The target keeps its mode and a
# read-only one is refused; being a new file, it keeps no hard link, ACL or extended attribute of the old one.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

# The file being made in the scratch folder; the exit trap removes it if it is still there.
NEW_FILE=""
readonly SCRATCH_DIR="$CACHE_DIR/write-code-point"
readonly HIGHEST_SCALAR=$((0x10FFFF))
readonly FIRST_SURROGATE=$((0xD800))
readonly LAST_SURROGATE=$((0xDFFF))

main() {
  (($# == 3)) || die "usage: scripts/write-code-point.sh <file> <line> <code point>; $# arguments given"
  local target code_point
  target="$(resolve_target "$1")"
  require_line_of "$target" "$2"
  [[ -w "$target" ]] || die "the file is read-only; make it writable first, or write another"
  code_point="$(read_scalar_value "$3")"
  insert_character "$target" "$2" "$code_point"
}

# Prints the real path of the file a repository path names, or ends with one `error:` line when the path is not a
# plain relative one or names no file inside the checkout once its links are followed.
resolve_target() {
  local path=$1 root real
  require_plain_path "$path"
  root="$(realpath -e -- "$REPO_ROOT" 2>/dev/null)" \
    || die "the repository's root $(escaped "$REPO_ROOT") cannot be found; run the script from a checkout"
  real="$(realpath -e -- "$root/$path" 2>/dev/null)" \
    || die "$(escaped "$path") is no file of the checkout; give an existing one"
  [[ -f "$real" && "$real" == "$root"/* ]] \
    || die "$(escaped "$path") is not a file inside the checkout; links may not leave it"
  printf '%s\n' "$real"
}

# Ends with one `error:` line when the path is empty, absolute, holds a control character or climbs with `..`.
require_plain_path() {
  [[ -n "$1" && "$1" != /* ]] || die "$(escaped "$1") is not a path from the repository's root; give a relative one"
  [[ "$1" != *[[:cntrl:]]* ]] || die "$(escaped "$1") holds a control character; give a path without one"
  [[ "/$1/" != *"/../"* ]] || die "$(escaped "$1") holds a '..'; give the path from the repository's root"
}

# The file has the line when it has at least that many (a last line without its newline counts).
# Usage: require_line_of <real file> <line>
require_line_of() {
  [[ "$2" =~ ^[1-9][0-9]{0,8}$ ]] || die "the line $(escaped "$2") is not a line number from 1; give a whole number"
  local lines
  lines="$(count_lines "$1")"
  ((lines > 0)) || die "the file is empty, so it has no line to write before; give a file with a line"
  (($2 <= lines)) || die "line $2 is past the end: the file has $lines; give a line from 1 to $lines"
}

# Prints the file's number of lines. grep's status 1 only says it found none; 2 says it could not read the file.
count_lines() {
  local status=0
  grep -c '' -- "$1" 2>/dev/null || status=$?
  ((status <= 1)) || die "the file cannot be read; make it readable first, or write another"
}

# Prints the code point as a decimal number, or ends with one `error:` line when it is no Unicode scalar value.
read_scalar_value() {
  local hex=${1#[Uu]+} value
  [[ "$hex" =~ ^[0-9A-Fa-f]{1,6}$ ]] \
    || die "the code point $(escaped "$1") is not 1 to 6 hex digits; write it as 202E or U+202E"
  value=$((16#$hex))
  if ((value > HIGHEST_SCALAR || (value >= FIRST_SURROGATE && value <= LAST_SURROGATE))); then
    die "U+$hex is no Unicode scalar value (a surrogate, or above U+10FFFF); give another"
  fi
  printf '%s\n' "$value"
}

# The scratch folder lies in the checkout, so the move is one rename.
# Usage: insert_character <real file> <line> <code point, decimal>
insert_character() {
  local file=$1 offset
  offset="$(head -n $(($2 - 1)) -- "$file" | wc -c)"
  mkdir -p -- "$SCRATCH_DIR"
  NEW_FILE="$(mktemp -- "$SCRATCH_DIR/new.XXXXXX")"
  trap 'rm -f -- "$NEW_FILE"' EXIT
  {
    head -c "$offset" -- "$file"
    print_utf8 "$3"
    tail -c "+$((offset + 1))" -- "$file"
  } >"$NEW_FILE"
  chmod --reference="$file" -- "$NEW_FILE"
  mv -- "$NEW_FILE" "$file"
}

# Prints the character's UTF-8 bytes, each as an octal escape made here from its number.
print_utf8() {
  local byte
  for byte in $(utf8_bytes "$1"); do
    printf '%b' "\\0$(printf '%03o' "$byte")"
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

# Prints an argument for a message with every byte outside printable ASCII escaped: in a UTF-8 locale `%q` would
# leave a bidirectional control raw, so it runs in the C locale.
escaped() {
  local LC_ALL=C
  printf '%q' "$1"
}

main "$@"
