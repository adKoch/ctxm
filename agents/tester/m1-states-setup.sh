#!/usr/bin/env bash
# Adds project "states" (modified, unchanged, missing, unreadable files; no conflict) to a root of m4-setup.sh.
# Usage: m1-states-setup.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
run() { env -i PATH="$PATH" HOME="$root/home" CTXM_LIBRARY="$root/lib" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t "$ctxm" "$@"; }
L=$root/lib/local; mkdir -p "$L/templates/four" "$L/fragments/four"
for f in mod same miss unread; do
  printf '[[entry]]\nfragment = "four/%s.txt"\ntarget = "%s.txt"\nmerge-type = "replace"\n\n' $f $f >> "$L/templates/four/template.toml"
  echo "$f" > "$L/fragments/four/$f.txt"
done
git -C "$root/lib" add -A >/dev/null; git -C "$root/lib" commit -qm four
mkdir -p "$root/states"; echo y | run -C "$root/states" apply four >/dev/null 2>&1
echo changed > "$root/states/mod.txt"; rm "$root/states/miss.txt"; chmod 000 "$root/states/unread.txt"
run -C "$root/states" status
