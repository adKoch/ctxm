# shellcheck shell=bash
# The lint and format steps for scripts/' own files: shellcheck on the shell scripts and the bash stand-ins, Biome
# (scripts/biome.json) and the type check (scripts/tsconfig.json; scripts/tsconfig.in-page.json for look.mjs, whose
# code runs in the page) on the .mjs files and the Node stand-ins. Sourced after common.sh and web.sh, whose packages
# of web/ it uses; runs inside the dev shell. Every list of paths is NUL-separated, so any name survives it.

# Both tools take files by extension, and a stand-in has none: each Node stand-in is checked as a copy at its own path
# with .mjs added, in a folder of the run's own under this one, so two stand-ins of one name, or two runs at once,
# never share a copy. The folder is removed when the run ends, unless the run is stopped in the middle.
STANDIN_COPIES_DIR="$CACHE_DIR/script-standins"

# Shellcheck on every scripts/**/*.sh and the bash stand-ins, once every stand-in is known to be one of the two kinds.
scripts_shell_lint() {
  local files
  require_known_standin_interpreters
  mapfile -d '' files < <(shell_script_files)
  (cd "$REPO_ROOT" && shellcheck -x "${files[@]}")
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
  mapfile -d '' unknown < <(standins_run_by other)
  ((${#unknown[@]} == 0)) && return
  for path in "${unknown[@]}"; do
    shown+=("$(printf '%q' "$path")")
  done
  die "stand-ins run by neither node nor bash: ${shown[*]}; start each with #!/usr/bin/env node or" \
    "#!/usr/bin/env bash, so lint checks it"
}

# Every shell script under scripts/, and the stand-ins written in bash, from the repository's root.
shell_script_files() {
  (cd "$REPO_ROOT" && find scripts -name '*.sh' -print0 | sort -z)
  standins_run_by bash
}

# The extension-less stand-ins (tests/standins/) whose first line starts $1 (node, bash, or other for any else),
# from the repository's root.
standins_run_by() {
  local path
  while IFS= read -r -d '' path; do
    if [[ "$(standin_interpreter "$path")" == "$1" ]]; then
      printf '%s\0' "$path"
    fi
  done < <(cd "$REPO_ROOT" && find scripts -path '*/tests/standins/*' -type f -print0 | sort -z)
}

standin_interpreter() {
  case "$(head -n 1 "$REPO_ROOT/$1")" in
    "#!/usr/bin/env node") printf 'node\n' ;;
    "#!/usr/bin/env bash") printf 'bash\n' ;;
    *) printf 'other\n' ;;
  esac
}

# Run from the copies' folder, each finding names the stand-in by its own path, with .mjs added.
check_node_standins() {
  local copies status=0
  copies="$(copy_node_standins lint)"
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

# Formats the copies and puts back each one that changed, over its own stand-in and no other.
format_node_standins() {
  local copies status=0
  copies="$(copy_node_standins format)"
  format_standin_copies "$copies" || status=$?
  rm -rf "$copies"
  return "$status"
}

format_standin_copies() {
  (cd "$1" && biome check --write --linter-enabled=false --config-path="$REPO_ROOT/scripts" .) &&
    write_back_formatted_standins "$1"
}

write_back_formatted_standins() {
  local path
  while IFS= read -r -d '' path; do
    if ! cmp -s "$REPO_ROOT/$path" "$1/$path.mjs"; then
      cp "$1/$path.mjs" "$REPO_ROOT/$path" || return
    fi
  done < <(standins_run_by node)
}

# Makes the run's own folder of copies, named after the step ($1), with the type check's config for them, and prints
# its path. The config extends scripts/tsconfig.json, three folders up from every such folder.
copy_node_standins() {
  local copies path
  mkdir -p "$STANDIN_COPIES_DIR"
  copies="$(mktemp -d "$STANDIN_COPIES_DIR/$1-XXXXXX")"
  while IFS= read -r -d '' path; do
    mkdir -p "$copies/${path%/*}" && cp "$REPO_ROOT/$path" "$copies/$path.mjs" || return
  done < <(standins_run_by node)
  printf '{ "extends": "../../../scripts/tsconfig.json", "include": ["scripts/**/*.mjs"], "exclude": [] }\n' \
    >"$copies/tsconfig.json"
  printf '%s\n' "$copies"
}
