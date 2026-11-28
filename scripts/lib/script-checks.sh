# shellcheck shell=bash
# The lint and format steps for scripts/' own files: shellcheck on the shell scripts and the bash stand-ins, Biome
# (scripts/biome.json) and the type check (scripts/tsconfig.json; scripts/tsconfig.in-page.json for
# scripts/browser/lib/in-page/, whose code runs in the page) on the .mjs files and the Node stand-ins. Sourced after
# common.sh and web.sh, whose packages of web/ it uses; runs inside the dev shell. Every list of paths is read NUL-separated into an array, so any name
# survives it, and a list find could not make whole ends the run.

# Both tools take files by extension, and a stand-in has none: each Node stand-in is checked as a copy at its own path
# with .mjs added, in a folder of the run's own under this one, so two stand-ins of one name, or two runs at once,
# never share a copy. The folder is removed when the run ends, unless the run is stopped in the middle.
STANDIN_COPIES_DIR="$CACHE_DIR/script-standins"

# Shellcheck on every scripts/**/*.sh and the bash stand-ins, once every stand-in is known to be one of the two kinds.
scripts_shell_lint() {
  local shell_scripts bash_standins
  require_known_standin_interpreters
  find_scripts_files shell_scripts -name '*.sh'
  standins_run_by bash bash_standins
  (cd "$REPO_ROOT" && shellcheck -x "${shell_scripts[@]}" "${bash_standins[@]}")
}

# Format check and lint (Biome) and type check (tsc) of the scripts' .mjs files and the Node stand-ins.
scripts_mjs_lint() {
  link_web_node_modules
  (cd "$REPO_ROOT/scripts" && biome ci --colors=off --error-on-warnings .)
  (cd "$REPO_ROOT/scripts" && "$WEB_DIR/node_modules/.bin/tsc" -p tsconfig.json)
  (cd "$REPO_ROOT/scripts" && "$WEB_DIR/node_modules/.bin/tsc" -p tsconfig.in-page.json)
  check_node_standins
}

scripts_mjs_format() {
  (cd "$REPO_ROOT/scripts" && biome check --write --linter-enabled=false .)
  format_node_standins
}

# A stand-in neither lint nor format knows would be checked by no tool, saying nothing.
require_known_standin_interpreters() {
  local unknown path shown=()
  standins_run_by other unknown
  ((${#unknown[@]} == 0)) && return
  for path in "${unknown[@]}"; do
    shown+=("$(printf '%q' "$path")")
  done
  die "stand-ins run by neither node nor bash: ${shown[*]}; start each with #!/usr/bin/env node or" \
    "#!/usr/bin/env bash, so lint checks it"
}

# Fills the array named $2 with the stand-ins (tests/standins/, extension-less) whose first line starts $1: node,
# bash, or other for any else.
standins_run_by() {
  local -n chosen=$2
  local every_standin path
  find_scripts_files every_standin -path '*/tests/standins/*' -type f
  chosen=()
  for path in "${every_standin[@]}"; do
    if [[ "$(standin_interpreter "$path")" == "$1" ]]; then
      chosen+=("$path")
    fi
  done
}

standin_interpreter() {
  case "$(head -n 1 "$REPO_ROOT/$1")" in
    "#!/usr/bin/env node") printf 'node\n' ;;
    "#!/usr/bin/env bash") printf 'bash\n' ;;
    *) printf 'other\n' ;;
  esac
}

# Fills the array named $1 with the paths under scripts/ that find's tests (the arguments after it) match, sorted,
# from the repository's root. A folder find could not read may hide a file, so the list is then not taken as whole.
find_scripts_files() {
  local -n found=$1
  shift
  # shellcheck disable=SC2034 # found names the caller's array, which this fills
  mapfile -d '' found < <(cd "$REPO_ROOT" && find scripts "$@" -print0 | sort -z)
  wait "$!" || refuse_unreadable_scripts_folders
}

refuse_unreadable_scripts_folders() {
  local folders shown=() folder
  mapfile -d '' folders < <(cd "$REPO_ROOT" && find scripts -type d \( ! -readable -o ! -executable \) -prune -print0 \
    2>/dev/null | sort -z)
  for folder in "${folders[@]}"; do
    shown+=("$(printf '%q' "$folder")")
  done
  die "the files under scripts/ could not all be listed (above): ${shown[*]:-scripts}; make every folder there" \
    "readable, or the files in it go unchecked"
}

# Run from the copies' folder, each finding names the stand-in by its own path, with .mjs added.
check_node_standins() {
  local standins copies status=0
  standins_run_by node standins
  copies="$(copy_node_standins lint "${standins[@]}")"
  check_standin_copies "$copies" || status=$?
  rm -rf "$copies"
  ((status == 0)) || refuse_node_standins
}

check_standin_copies() {
  (cd "$1" && biome ci --colors=off --error-on-warnings --config-path="$REPO_ROOT/scripts" . &&
    "$WEB_DIR/node_modules/.bin/tsc" -p tsconfig.json)
}

refuse_node_standins() {
  die "Node stand-ins fail the check (above, each named by its path with .mjs added, the name of the copy checked);" \
    "fix the stand-in itself"
}

# Formats the copies, then puts back each one that changed, over its own stand-in and no other.
format_node_standins() {
  local standins copies status=0
  standins_run_by node standins
  copies="$(copy_node_standins format "${standins[@]}")"
  { format_standin_copies "$copies" && write_back_formatted_standins "$copies" "${standins[@]}"; } || status=$?
  rm -rf "$copies"
  return "$status"
}

format_standin_copies() {
  (cd "$1" && biome check --write --linter-enabled=false --config-path="$REPO_ROOT/scripts" .)
}

# Usage: write_back_formatted_standins <copies' folder> <stand-in> ...
write_back_formatted_standins() {
  local copies=$1 path
  shift
  for path in "$@"; do
    if ! cmp -s "$REPO_ROOT/$path" "$copies/$path.mjs"; then
      cp "$copies/$path.mjs" "$REPO_ROOT/$path" || return
    fi
  done
}

# Makes the run's own folder of copies of the stand-ins given, named after the step, with the type check's config for
# them, and prints its path. The config extends scripts/tsconfig.json, three folders up from every such folder.
# Usage: copy_node_standins <step> <stand-in> ...
copy_node_standins() {
  local copies path
  mkdir -p "$STANDIN_COPIES_DIR"
  copies="$(mktemp -d "$STANDIN_COPIES_DIR/$1-XXXXXX")"
  shift
  for path in "$@"; do
    mkdir -p "$copies/${path%/*}" && cp "$REPO_ROOT/$path" "$copies/$path.mjs" || return
  done
  printf '{ "extends": "../../../scripts/tsconfig.json", "include": ["scripts/**/*.mjs"], "exclude": [] }\n' \
    >"$copies/tsconfig.json"
  printf '%s\n' "$copies"
}
