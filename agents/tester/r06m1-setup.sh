#!/usr/bin/env bash
# 0.6 milestone 1: a library with a chain, a diamond, a fork with a deleted source, a plain and a broken template.
# Usage: r06m1-setup.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2
export HOME=$root/home CTXM_LIBRARY=$root/lib GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mkdir -p "$HOME"; "$ctxm" library init >/dev/null
L=$CTXM_LIBRARY/local; T=$L/templates
mk() { mkdir -p "$T/$1"; printf '%b' "$2" > "$T/$1/template.toml"; }
mk agents-base ''
mk agents-metawork '[[entry]]\nlink = "agents-base"\n'
mk game-code '[[entry]]\nlink = "agents-metawork"\n'
mk both '[[entry]]\nlink = "agents-base"\n\n[[entry]]\nlink = "agents-metawork"\n'
mk plain '[template]\ndescription = "Nothing"\n'
mk broken '[[entry]]\nnope = 1\n'
mk src-a ''
mk src-gone ''
git -C "$CTXM_LIBRARY" add -A; git -C "$CTXM_LIBRARY" commit -qm base
c=$(git -C "$CTXM_LIBRARY" rev-parse --short HEAD)
mk forked "[template]\nforked-from = [\"src-a@$c\", \"src-gone@$c\"]\n"
git -C "$CTXM_LIBRARY" add -A; git -C "$CTXM_LIBRARY" commit -qm forked
git -C "$CTXM_LIBRARY" rm -rq "local/templates/src-gone"; git -C "$CTXM_LIBRARY" commit -qm delete
