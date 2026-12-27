#!/usr/bin/env bash
# A program for NONOS as the loader takes it, checked before it is kept:
#   userland/nonos_lua/check-built.sh PROGRAM SYSROOT [ARCH]
# a static PIE for the machine with no loader named, relative relocations
# alone, and every function that traps into the kernel one of the NONOS C
# library or its start files, so no call escapes the library. Any other
# answer refuses it. The program is read with the LLVM tools, which read
# ELF on any build machine; those of a Mac read only its own format.
set -euo pipefail
BIN="$1" SYSROOT="$2" ARCH="${3:-x86_64}"
case "$ARCH" in
	x86_64) REL=R_X86_64_ TRAP=syscall MACHINE=X86-64 ;;
	aarch64) REL=R_AARCH64_ TRAP=svc MACHINE=AArch64 ;;
	*) echo "nonos_lua: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
fail() { echo "nonos_lua: $BIN: $*" >&2; exit 1; }
# Each table is read whole before it is judged, so a reader that fails
# stops the check rather than answering for it.
header="$(llvm-readelf -h "$BIN")"
dynamic="$(llvm-readelf -dW "$BIN")"
segments="$(llvm-readelf -lW "$BIN")"
relocations="$(llvm-readelf -rW "$BIN")"
grep -q 'Type: *DYN ' <<< "$header" || fail "not a PIE"
grep -q 'FLAGS_1.*PIE' <<< "$dynamic" || fail "not a PIE"
grep -q "Machine:.*$MACHINE" <<< "$header" || fail "built for another machine"
! grep -q INTERP <<< "$segments" || fail "names a loader"
! grep -q NEEDED <<< "$dynamic" || fail "needs a shared library"
others="$(awk -v rel="$REL" 'index($3, rel) == 1 && $3 != rel "RELATIVE"' <<< "$relocations")"
[ -z "$others" ] || fail "relocations other than relative ones: $(echo "$others" | head -3)"
lib="$(mktemp)" traps="$(mktemp)"
trap 'rm -f "$lib" "$traps"' EXIT
llvm-nm --defined-only "$SYSROOT/lib/libc.a" "$SYSROOT"/lib/crt[1in].o 2>/dev/null | awk 'NF == 3 {print $3}' | sort -u > "$lib"
llvm-objdump -d "$BIN" | awk -v trap="$TRAP" '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} $0 ~ "\t" trap "([ \t]|$)" {print f}' | sort -u > "$traps"
[ -s "$traps" ] || fail "no trap at all: the C library is not linked"
outside="$(comm -23 "$traps" "$lib")"
[ -z "$outside" ] || fail "traps outside the NONOS C library: $outside"
echo "nonos_lua: $(basename "${BIN%.unchecked}") is a static PIE for $ARCH, $(wc -l < "$traps") functions trap, all in the C library"
