#!/usr/bin/env bash
# A program for NONOS as the loader takes it, checked before it is kept:
#   userland/nonos_lua/check-built.sh PROGRAM SYSROOT [ARCH]
# a static PIE for the machine with no loader named, relative relocations
# alone, and every function that traps into the kernel one of the NONOS C
# library or its start files, so no call escapes the library. Any other
# answer refuses it.
set -euo pipefail
BIN="$1" SYSROOT="$2" ARCH="${3:-x86_64}"
case "$ARCH" in
	x86_64) REL=R_X86_64_ TRAP=syscall DIS=objdump NM=nm MACHINE=X86-64 ;;
	aarch64) REL=R_AARCH64_ TRAP=svc DIS=llvm-objdump NM=llvm-nm MACHINE=AArch64 ;;
	*) echo "nonos_lua: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
fail() { echo "nonos_lua: $BIN: $*" >&2; exit 1; }
readelf -h "$BIN" | grep -q 'DYN (Position-Independent' || fail "not a PIE"
readelf -h "$BIN" | grep -q "Machine:.*$MACHINE" || fail "built for another machine"
! readelf -lW "$BIN" | grep -q INTERP || fail "names a loader"
! readelf -dW "$BIN" | grep -q NEEDED || fail "needs a shared library"
others="$(readelf -rW "$BIN" | awk -v rel="$REL" 'index($3, rel) == 1 && $3 != rel "RELATIVE"')"
[ -z "$others" ] || fail "relocations other than relative ones: $(echo "$others" | head -3)"
lib="$(mktemp)" traps="$(mktemp)"
trap 'rm -f "$lib" "$traps"' EXIT
"$NM" --defined-only "$SYSROOT/lib/libc.a" "$SYSROOT"/lib/crt[1in].o 2>/dev/null | awk 'NF == 3 {print $3}' | sort -u > "$lib"
"$DIS" -d "$BIN" | awk -v trap="$TRAP" '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} $0 ~ "\t" trap "([ \t]|$)" {print f}' | sort -u > "$traps"
[ -s "$traps" ] || fail "no trap at all: the C library is not linked"
outside="$(comm -23 "$traps" "$lib")"
[ -z "$outside" ] || fail "traps outside the NONOS C library: $outside"
echo "nonos_lua: $(basename "${BIN%.unchecked}") is a static PIE for $ARCH, $(wc -l < "$traps") functions trap, all in the C library"
