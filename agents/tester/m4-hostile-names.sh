#!/usr/bin/env bash
# Which hostile characters can a template's target name hold? Usage: m4-hostile-names.sh <root> <ctxm>
set -uo pipefail
root=$1; ctxm=$2
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
run() { env -i PATH="$PATH" HOME="$root/home" CTXM_LIBRARY="$root/lib" "$ctxm" "$@"; }
mkdir -p "$root/home" "$root/names"
run library init >/dev/null 2>&1
L=$root/lib/local
mkdir -p "$L/fragments/n"
echo x > "$L/fragments/n/f.txt"
for kind in rlo:'\xe2\x80\xae' zwsp:'\xe2\x80\x8b' nbsp:'\xc2\xa0'; do
  label=${kind%%:*}; bytes=${kind#*:}
  ch=$(printf "$bytes")
  mkdir -p "$L/templates/$label"
  printf '[[entry]]\nfragment = "n/f.txt"\ntarget = "a%sb.txt"\nmerge-type = "replace"\n' "$ch" > "$L/templates/$label/template.toml"
done
git -C "$root/lib" add -A >/dev/null
git -C "$root/lib" commit -qm names
for label in rlo zwsp nbsp; do
  mkdir -p "$root/names/$label"
  echo "== $label"
  echo y | run -C "$root/names/$label" apply "$label" 2>&1 | tail -3
  ls "$root/names/$label" | od -c | head -3
done
