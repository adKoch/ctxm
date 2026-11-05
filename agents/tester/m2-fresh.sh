#!/usr/bin/env bash
# fresh root: m2-fresh.sh <S> <ctxm> ; makes $S/root
T=$(cd "$(dirname "$0")" && pwd); rm -rf "$1/root"; mkdir -p "$1/root"; bash "$T/m4-setup.sh" "$1/root" "$2" >/dev/null 2>&1; bash "$T/m4-hostile-setup.sh" "$1/root" "$2" >/dev/null 2>&1; echo fresh
