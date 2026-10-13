#!/usr/bin/env bash
# Adds to a root made by m4-setup.sh: a template `hostile` and a project whose folder name, and whose managed file's
# name and content, hold RLO (U+202E), ZWSP (U+200B) and NBSP (U+00A0); its file is left conflicted by an update.
# Usage: m4-hostile-setup.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
run() { env -i PATH="$PATH" HOME="$root/home" CTXM_LIBRARY="$root/lib" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t "$ctxm" "$@"; }
rlo=$(printf '\xe2\x80\xae'); zwsp=$(printf '\xe2\x80\x8b'); nbsp=$(printf '\xc2\xa0')
L=$root/lib/local
mkdir -p "$L/templates/hostile" "$L/fragments/hostile"
printf '[[entry]]\nfragment = "hostile/f.txt"\ntarget = "ev%sil.txt"\nmerge-type = "replace"\n' "$nbsp" > "$L/templates/hostile/template.toml"
printf 'line\nbase%sbase\n' "$rlo" > "$L/fragments/hostile/f.txt"
git -C "$root/lib" add -A >/dev/null
git -C "$root/lib" commit -qm hostile-first
project="$root/ho${rlo}st${zwsp}d${nbsp}ir"
mkdir -p "$project"
echo y | run -C "$project" apply hostile >/dev/null 2>&1
printf 'line\nlocal%s%slocal\n' "$zwsp" "$nbsp" > "$project/ev${nbsp}il.txt"
printf 'line\nlib%s%slib\n' "$nbsp" "$rlo" > "$L/fragments/hostile/f.txt"
git -C "$root/lib" add -A >/dev/null
git -C "$root/lib" commit -qm hostile-second
echo y | run -C "$project" update >/dev/null 2>&1 || echo "hostile update rc=$? (2 expected)"
run -C "$project" status || true
