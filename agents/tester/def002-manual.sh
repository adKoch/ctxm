#!/usr/bin/env bash
# DEF-002 by hand. Usage: def002-manual.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2
export HOME=$root/home CTXM_LIBRARY=$root/lib GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mkdir -p "$HOME" "$root/p"
run() { env -i PATH="$PATH" HOME="$HOME" CTXM_LIBRARY="$CTXM_LIBRARY" "$ctxm" "$@"; }
run library init >/dev/null 2>&1
L=$CTXM_LIBRARY/local
mkdir -p "$L/templates/t" "$L/fragments/t"
printf '[[entry]]\nfragment = "t/a.sh"\ntarget = ".claude/hooks/a.sh"\n' > "$L/templates/t/template.toml"
echo 'echo hi' > "$L/fragments/t/a.sh"
git -C "$CTXM_LIBRARY" add -A >/dev/null
git -C "$CTXM_LIBRARY" commit -qm first
echo "before:"; ls -A "$root/p"
echo y | run -C "$root/p" apply t >/dev/null 2>&1
echo "after apply:"; find "$root/p" | sort
echo y | run -C "$root/p" unapply 2>&1 | tail -2
echo "exit=$?"; echo "after unapply:"; ls -A "$root/p"; echo "(end)"
