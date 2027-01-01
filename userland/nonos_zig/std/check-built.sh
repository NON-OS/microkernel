#!/usr/bin/env bash
# A program for NONOS as the loader takes it, checked before it is kept:
#   userland/nonos_zig/std/check-built.sh PROGRAM SYSROOT
# a static PIE with no loader named, relative relocations alone, and every
# function that traps into the kernel one of the NONOS C library or its
# start files, so no call escapes the library. Any other answer refuses it.
# The program is read with the LLVM tools, which read ELF on any build
# machine; those of a Mac read only its own format.
set -euo pipefail
BIN="$1" SYSROOT="$2"
fail() { echo "nonos_zig std: $BIN: $*" >&2; exit 1; }
file -b "$BIN" | grep -q "static-pie linked" || fail "not a static PIE"
# Each table is read whole before it is judged, so a reader that fails
# stops the check rather than answering for it.
header="$(llvm-readelf -hW "$BIN")"
segments="$(llvm-readelf -lW "$BIN")"
relocations="$(llvm-readelf -rW "$BIN")"
# The relocation prefix and the trap of each machine the C library is built for.
machine="$(sed -n 's/^ *Machine: *//p' <<< "$header")"
case "$machine" in
	*X86-64) PREFIX=R_X86_64_ TRAP=syscall ;;
	AArch64) PREFIX=R_AARCH64_ TRAP=svc ;;
	*) fail "for a machine with no port: $machine" ;;
esac
! grep -q INTERP <<< "$segments" || fail "names a loader"
others="$(awk -v p="$PREFIX" 'index($3, p) == 1 && $3 != p "RELATIVE"' <<< "$relocations")"
[ -z "$others" ] || fail "relocations other than relative ones: $(echo "$others" | head -3)"
lib="$(mktemp)" traps="$(mktemp)"
trap 'rm -f "$lib" "$traps"' EXIT
llvm-nm --defined-only "$SYSROOT/lib/libc.a" "$SYSROOT"/lib/crt[1in].o 2>/dev/null | awk 'NF == 3 {print $3}' | sort -u > "$lib"
llvm-objdump -d "$BIN" | awk -v t="\t$TRAP" '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} index($0, t) {print f}' | sort -u > "$traps"
[ -s "$traps" ] || fail "no trap at all: the C library is not linked"
outside="$(comm -23 "$traps" "$lib")"
[ -z "$outside" ] || fail "traps outside the NONOS C library: $outside"
echo "nonos_zig std: $(basename "$BIN") is a static PIE, $(wc -l < "$traps") functions trap, all in the C library"
