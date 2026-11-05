#!/usr/bin/env bash
# The 0.4 browser tier: the 0.3 set (which includes 0.2) via run-r03.sh, plus the 0.4 editor flows, each on a fresh root, in parallel.
# Usage: run-r04.sh <scratch> <ctxm>   Output: <scratch>/*.out, shots in <scratch>/shots.  Needs node 24 and google-chrome (nix develop).
set -uo pipefail
T=$(cd "$(dirname "$0")" && pwd); W=$(cd "$T/../.." && pwd)
S=${1:?scratch dir}; C=$(realpath "${2:?ctxm}")
rm -rf "$S"; mkdir -p "$S"
"$T/run-r03.sh" "$S/r03" "$C" > "$S/r03.summary" 2>&1 &
for f in 1 2 3 4 5; do mkdir -p "$S/f$f"; "$T/m2-fresh.sh" "$S/f$f" "$C" >/dev/null 2>&1; done
cd "$W" || exit 1
mkdir -p "$S/shots"
for f in 1 2 3 4 5; do node "$T/m2-flow$f.mjs" "$S/f$f/root" "$C" "$S/shots" > "$S/flow$f.out" 2>&1 & done
wait
cat "$S/r03.summary"
for f in 1 2 3 4 5; do printf 'flow%s: ' "$f"; tail -n 2 "$S/flow$f.out" | tr '\n' ' '; echo; done
grep -h "^FAIL\|^ERR" "$S"/flow*.out
grep -h "CSP:" "$S"/flow*.out
