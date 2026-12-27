#!/usr/bin/env bash
# Objects for NONOS, checked before they are linked:
#   userland/nonos_lua/check-object.sh ARCH OBJECT...
# A trap in an object (syscall on x86_64, svc on aarch64) is a call the
# NONOS C library would never see, so an object that holds one is refused
# and named with the functions that trap. Lua is C over the C library and
# holds none. The disassembler is LLVM's, which reads ELF on any build
# machine; the objdump of a Mac reads only its own format.
set -euo pipefail
ARCH="$1"
shift
case "$ARCH" in
	x86_64) TRAP=syscall ;;
	aarch64) TRAP=svc ;;
	*) echo "nonos_lua: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
[ $# -gt 0 ] || { echo "nonos_lua: no object to check" >&2; exit 2; }
bad=0
for obj in "$@"; do
	traps="$(llvm-objdump -d "$obj" | awk -v trap="$TRAP" '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} $0 ~ "\t" trap "([ \t]|$)" {print f}' | sort -u)"
	if [ -n "$traps" ]; then
		echo "nonos_lua: $obj traps into the kernel itself in:" $traps >&2
		bad=1
	fi
done
exit $bad
