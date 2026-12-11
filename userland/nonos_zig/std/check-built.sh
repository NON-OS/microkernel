#!/usr/bin/env bash
# A program for NONOS as the loader takes it, checked before it is kept:
#   userland/nonos_zig/std/check-built.sh PROGRAM SYSROOT
# a static PIE with no loader named, relative relocations alone, and every
# function that traps into the kernel one of the NONOS C library or its
# start files, so no call escapes the library. Any other answer refuses it.
set -euo pipefail
BIN="$1" SYSROOT="$2"
fail() { echo "nonos_zig std: $BIN: $*" >&2; exit 1; }
file -b "$BIN" | grep -q "static-pie linked" || fail "not a static PIE"
! readelf -lW "$BIN" | grep -q INTERP || fail "names a loader"
others="$(readelf -rW "$BIN" | awk 'index($3, "R_X86_64_") == 1 && $3 != "R_X86_64_RELATIVE"')"
[ -z "$others" ] || fail "relocations other than relative ones: $(echo "$others" | head -3)"
lib="$(mktemp)" traps="$(mktemp)"
trap 'rm -f "$lib" "$traps"' EXIT
nm --defined-only "$SYSROOT/lib/libc.a" "$SYSROOT"/lib/crt[1in].o 2>/dev/null | awk 'NF == 3 {print $3}' | sort -u > "$lib"
objdump -d "$BIN" | awk '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} /\tsyscall/ {print f}' | sort -u > "$traps"
[ -s "$traps" ] || fail "no trap at all: the C library is not linked"
outside="$(comm -23 "$traps" "$lib")"
[ -z "$outside" ] || fail "traps outside the NONOS C library: $outside"
echo "nonos_zig std: $(basename "$BIN") is a static PIE, $(wc -l < "$traps") functions trap, all in the C library"
