#!/usr/bin/env bash
# TSK-109 manual probes of `ctxm template add <name> <folder>` with the debug binary, isolated HOME and library.
set -u
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
BIN="$REPO/target/debug/ctxm"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export HOME="$T/home" CTXM_LIBRARY="$T/lib" NO_COLOR=1
mkdir -p "$HOME" "$T/kit/.claude/agents" "$T/kit/scripts" "$T/kit/docs"
c() { echo "\$ ctxm $*"; "$BIN" "$@"; echo "[exit $?]"; }
head_of() { git -C "$CTXM_LIBRARY" rev-parse --short HEAD; }
count() { git -C "$CTXM_LIBRARY" rev-list --count HEAD; }

printf '# Notes\n' >"$T/kit/CLAUDE.md"
printf '{}\n' >"$T/kit/.claude/settings.json"
printf '# Worker\n' >"$T/kit/.claude/agents/worker.md"
printf '#!/bin/sh\nexit 0\n' >"$T/kit/scripts/check.sh"
printf 'a = 1\n' >"$T/kit/docs/conf.toml"
printf 'plain\n' >"$T/kit/docs/notes.txt"
printf '\0\1\2binary' >"$T/kit/docs/blob.bin"

c library init
c template new base
echo "commits before: $(count)"
c template add base "$T/kit"
echo "commits after: $(count)  (expect +1)"
c show base

echo "=== second run: every file already there"
before="$(head_of)"
c template add base "$T/kit"
echo "head unchanged: $([[ "$before" == "$(head_of)" ]] && echo yes || echo NO); status: '$(git -C "$CTXM_LIBRARY" status --porcelain)'"

echo "=== skip-if-exists on a fresh template, trailing slash"
c template new other
c template add other "$T/kit/" --merge-type skip-if-exists
c show other

echo "=== folder with --target is refused"
c template new third
c template add third "$T/kit" --target x.md
echo "=== empty folder"
mkdir "$T/empty"
c template add third "$T/empty"
echo "=== missing path"
c template add third "$T/nope"
echo "=== uppercase / odd path in folder"
mkdir -p "$T/odd/Sub"
printf 'x\n' >"$T/odd/Sub/A.md"
b="$(head_of)"
c template add third "$T/odd"
echo "head unchanged: $([[ "$b" == "$(head_of)" ]] && echo yes || echo NO)"
echo "=== hostile: .git inside folder"
mkdir -p "$T/g/.git"
printf 'x\n' >"$T/g/.git/config"
printf 'ok\n' >"$T/g/ok.md"
b="$(head_of)"
c template add third "$T/g"
echo "head unchanged: $([[ "$b" == "$(head_of)" ]] && echo yes || echo NO); status: '$(git -C "$CTXM_LIBRARY" status --porcelain)'"
echo "=== single file as in 0.4"
c template add third "$T/kit/CLAUDE.md" --target CLAUDE.md --merge-type markdown-merge
c show third
echo "=== apply result into a project"
mkdir "$T/proj"
printf 'y\n' | "$BIN" -C "$T/proj" apply base >/dev/null 2>&1; echo "[apply exit $?]"
(cd "$T/proj" && find . -type f -not -path './.ctxm/*' | sort)
