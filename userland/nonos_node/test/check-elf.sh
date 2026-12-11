#!/usr/bin/env bash
# Whether a linked program is what NONOS loads and the NONOS C library
# serves:
#   check-elf.sh PROGRAM NONOS_MUSL_OUT ARCH
# a static position-independent executable for ARCH (x86_64 or aarch64)
# that names no dynamic loader, whose only relocations are relative ones,
# and whose every trap into the kernel (syscall on x86_64, svc on aarch64)
# is in a function of the NONOS C library or its start files. Prints how
# many functions trap; anything else is said on stderr and fails.
set -euo pipefail
BIN="$1" MUSL="$2"
case "$3" in
	x86_64) REL=R_X86_64_ TRAP=syscall MACHINE=X86-64 ;;
	aarch64) REL=R_AARCH64_ TRAP=svc MACHINE=AArch64 ;;
	*) echo "check-elf: no port for $3 (x86_64, aarch64)" >&2; exit 2 ;;
esac
fail() { echo "check-elf: $BIN: $*" >&2; exit 1; }
readelf -h "$BIN" | grep -q 'DYN (Position-Independent' || fail "not a PIE"
readelf -h "$BIN" | grep -q "Machine:.*$MACHINE" || fail "built for another machine"
! readelf -l "$BIN" | grep -q INTERP || fail "names a dynamic loader"
others="$(readelf -rW "$BIN" | awk -v rel="$REL" 'index($3, rel) == 1 && $3 != rel "RELATIVE"' | head -5)"
[ -z "$others" ] || fail "relocations other than relative: $others"
libc="$(llvm-nm --defined-only "$MUSL/sysroot/lib/libc.a" "$MUSL"/sysroot/lib/crt[1in].o 2>/dev/null |
	awk 'NF == 3 {print $3}' | sort -u)"
trapping="$(llvm-objdump -d "$BIN" |
	awk -v trap="$TRAP" '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} $0 ~ "\t" trap {print f}' | sort -u)"
[ -n "$trapping" ] || fail "no trap at all: the C library is not linked"
outside="$(comm -23 <(echo "$trapping") <(echo "$libc"))"
[ -z "$outside" ] || fail "traps outside the NONOS C library: $outside"
wc -l <<< "$trapping"
