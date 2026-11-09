#!/usr/bin/env bash
# TSK-110 manual probe: the installed ctxm (argument 1) serves the embedded web UI. Stops only the server it started.
set -u
BIN="$1"
T="$(mktemp -d)"
export HOME="$T/home" CTXM_LIBRARY="$T/lib"
mkdir -p "$HOME"
"$BIN" library init >/dev/null
"$BIN" serve --port 7611 >"$T/serve.out" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null; rm -rf "$T"' EXIT
sleep 2
cat "$T/serve.out"
curl -s http://127.0.0.1:7611/ | head -c 400
echo
