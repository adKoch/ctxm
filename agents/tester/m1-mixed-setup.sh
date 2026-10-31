#!/usr/bin/env bash
# Adds project "mixed": a.txt unchanged, b.txt modified, z.txt conflicted (to see conflicted files listed first).
set -euo pipefail
root=$1; ctxm=$2
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
run() { env -i PATH="$PATH" HOME="$root/home" CTXM_LIBRARY="$root/lib" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t "$ctxm" "$@"; }
L=$root/lib/local; mkdir -p "$L/templates/mix" "$L/fragments/mix"
for f in a b z; do printf '[[entry]]\nfragment = "mix/%s.txt"\ntarget = "%s.txt"\nmerge-type = "replace"\n\n' $f $f >> "$L/templates/mix/template.toml"; echo "$f" > "$L/fragments/mix/$f.txt"; done
git -C "$root/lib" add -A >/dev/null; git -C "$root/lib" commit -qm mix
mkdir -p "$root/mixed"; echo y | run -C "$root/mixed" apply mix >/dev/null 2>&1
echo local > "$root/mixed/z.txt"; echo local > "$root/mixed/b.txt"
echo lib > "$L/fragments/mix/z.txt"; git -C "$root/lib" add -A >/dev/null; git -C "$root/lib" commit -qm mix2
echo y | run -C "$root/mixed" update >/dev/null 2>&1 || true
run -C "$root/mixed" status
