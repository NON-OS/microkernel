#!/usr/bin/env bash
# Whether any object traps into the kernel by itself:
#   check-traps.sh ARCH OBJECT...
# Each object is disassembled and read for the trap of its machine, syscall
# on x86_64 or svc on aarch64. A trap in an object is a call the NONOS C
# library would never see, so the first object that holds one is named with
# the functions that trap, and the check fails.
set -euo pipefail
case "$1" in
	x86_64) TRAP=syscall ;;
	aarch64) TRAP=svc ;;
	*) echo "check-traps: no port for $1 (x86_64, aarch64)" >&2; exit 2 ;;
esac
shift
for o in "$@"; do
	traps="$(llvm-objdump -d "$o" | awk -v trap="$TRAP" '/>:$/ {f = $2} $0 ~ "\t" trap {print f}' | sort -u)"
	[ -z "$traps" ] || { echo "check-traps: $o traps into the kernel itself in:" $traps >&2; exit 1; }
done
