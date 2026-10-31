#!/usr/bin/env bash
# One setup for the 0.2 browser drivers (m1-nav, m1-ui, m1-look). Adds to a root made by m4-setup.sh (and
# m4-hostile-setup.sh): projects "my ünï proj #1 100%" and a markup-named one (names hard for an address), "states"
# (modified, unchanged, missing, unreadable; no conflict) and "mixed" (unchanged a, modified b, conflicted z).
# Usage: m1-setup.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2
run() { env -i PATH="$PATH" HOME="$root/home" CTXM_LIBRARY="$root/lib" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t "$ctxm" "$@"; }
L=$root/lib/local
for p in "my ünï proj #1 100%" '<img src=x onerror=alert(1)>&amp;'; do mkdir -p "$root/$p"; echo y | run -C "$root/$p" apply rust >/dev/null 2>&1; done
tmpl() { # name file...
  local n=$1; shift; mkdir -p "$L/templates/$n" "$L/fragments/$n"
  for f in "$@"; do printf '[[entry]]\nfragment = "%s/%s.txt"\ntarget = "%s.txt"\nmerge-type = "replace"\n\n' "$n" "$f" "$f" >> "$L/templates/$n/template.toml"; echo "$f" > "$L/fragments/$n/$f.txt"; done
}
tmpl four mod same miss unread; tmpl mix a b z
git -C "$root/lib" add -A >/dev/null; git -C "$root/lib" commit -qm extra
mkdir -p "$root/states" "$root/mixed"
echo y | run -C "$root/states" apply four >/dev/null 2>&1
echo changed > "$root/states/mod.txt"; rm "$root/states/miss.txt"; chmod 000 "$root/states/unread.txt"
echo y | run -C "$root/mixed" apply mix >/dev/null 2>&1
echo local > "$root/mixed/z.txt"; echo local > "$root/mixed/b.txt"
echo lib > "$L/fragments/mix/z.txt"; git -C "$root/lib" add -A >/dev/null; git -C "$root/lib" commit -qm mix2
echo y | run -C "$root/mixed" update >/dev/null 2>&1 || true
run -C "$root/mixed" status || true
