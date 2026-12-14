#!/usr/bin/env bash
# The development probe of the C library (overlay/dev/probe.c, adr/0006, the
# probe page), made by build.sh after libc.a: the object
# OUT/dev/nonos_dev_probe.o and its header beside it, outside the sysroot
# and never in libc.a, for cc-test alone. Compiled with the flags of libc.a
# and -fno-stack-protector -ffunction-sections -ffreestanding, which leaves
# no unwind table, so no relocation of one. It fails when libc.a
# defines either probe name, or the object any symbol but the two.
#
#   userland/nonos_musl/dev_probe.sh OUT CC CFLAGS
set -euo pipefail
[ "$#" -eq 3 ] || { echo "usage: dev_probe.sh OUT CC CFLAGS" >&2; exit 2; }
OUT="$1" CC="$2" CFLAGS="$3"
NM="${NONOS_NM:-llvm-nm}"
NAMES="nonos_dev_probe_local_sign nonos_dev_probe_tool_form"
fail() { echo "nonos_musl: $*" >&2; exit 1; }
mkdir -p "$OUT/dev"
cp "$OUT/src/dev/nonos_dev_probe.h" "$OUT/dev/"
# shellcheck disable=SC2086
"$CC" $CFLAGS -fno-stack-protector -ffunction-sections -std=c99 -ffreestanding \
	-nostdinc -isystem "$OUT/sysroot/include" -c "$OUT/src/dev/probe.c" -o "$OUT/dev/nonos_dev_probe.o"
in_libc="$("$NM" --defined-only "$OUT/sysroot/lib/libc.a" 2>/dev/null | awk -v names=" $NAMES " 'NF > 1 && index(names, " " $NF " ") {print $NF}')"
[ -z "$in_libc" ] || fail "libc.a defines a name of the development probe:" $in_libc
defined="$("$NM" --defined-only "$OUT/dev/nonos_dev_probe.o" | awk 'NF {print $NF}' | sort | tr '\n' ' ')"
[ "$defined" = "$NAMES " ] || fail "the development probe must define exactly $NAMES; it defines:" $defined
echo "nonos_musl: $OUT/dev/nonos_dev_probe.o (development only, outside the sysroot)"
