#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Java runtime for NONOS, checked on the build machine without running
# it (tools/nonos-native-check):
#   userland/nonos_java/check-native.sh [nonos_java-out [arch]]
# 1. objects: no object of the build traps into the kernel by itself:
#    every member of libjvm.a, which must be the one of the Zero VM, of the
#    static archive of every native library and of libffi.a (libffi.sh),
#    and the launcher objects. A call reaches the kernel only through the
#    NONOS C library (__nonos_syscall).
# 2. program: the static launcher, linked with HotSpot and the native
#    archives, is a static PIE with no loader and relative relocations
#    alone, and every function in it that traps is, instruction for
#    instruction, the function of that name in the NONOS C library.
# 3. bin/java of the image is that program, and it carries what the
#    runtime finds its parts by (patch 0003): a DT_HASH table and the names
#    JNI_CreateJavaVM, JNI_OnLoad_java, JIMAGE_Open and ZIP_Open exported.
# Running it needs a booted image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
[ "$ARCH" = x86_64 ] || { echo "nonos_java check: no port for $ARCH yet (x86_64)" >&2; exit 2; }
OUT="$(cd "${1:-$ROOT/target/nonos_java}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
CHECK="$ROOT/tools/nonos-native-check"
READELF="${NONOS_READELF:-llvm-readelf}"
B="$OUT/build"
LAUNCHER="$B/support/static-native/launcher/java"
LIBFFI="$OUT/libffi/lib/libffi.a"
fail() { echo "nonos_java check: $*" >&2; exit 1; }
[ -f "$LAUNCHER" ] || fail "no static launcher at $LAUNCHER: run build.sh first"

mapfile -t archives < <(find "$B/hotspot" "$B/support/native" -type f -path '*/static/*' -name 'lib*.a' | sort)
mapfile -t launcher < <(find "$B/support/static-native/launcher" -type f -name '*.o' | sort)
printf '%s\n' "${archives[@]}" | grep -q '/libjvm\.a$' || fail "no libjvm.a under $B/hotspot"
printf '%s\n' "${archives[@]}" | grep '/libjvm\.a$' | grep -qv '/variant-zero/' &&
	fail "a libjvm.a not of the Zero VM: the others write and run machine code"
[ -f "$LIBFFI" ] || fail "no libffi.a at $LIBFFI: run build.sh first"
[ "${#launcher[@]}" -gt 0 ] || fail "no launcher object under $B/support/static-native/launcher"
objects="$(bash "$CHECK" objects "$ARCH" "${archives[@]}" "$LIBFFI" "${launcher[@]}")" || fail "an object traps by itself"
program="$(bash "$CHECK" program "$ARCH" "$LAUNCHER" "$MUSL")" || fail "the launcher is not native"

cmp -s "$LAUNCHER" "$OUT/jdk/bin/java" || fail "$OUT/jdk/bin/java is not the static launcher"
"$READELF" -dW "$LAUNCHER" | grep -q '(HASH)' || fail "no DT_HASH: the runtime cannot find its parts by name"
"$READELF" --dyn-syms -W "$LAUNCHER" > "$OUT/dyn-syms.txt"
for name in JNI_CreateJavaVM JNI_OnLoad_java JIMAGE_Open ZIP_Open; do
	awk -v n="$name" '$8 == n && $7 != "UND" {f = 1} END {exit !f}' "$OUT/dyn-syms.txt" ||
		fail "$name is not exported"
done
echo "nonos_java check $ARCH: the Zero VM; ${#archives[@]} archives, libffi.a and ${#launcher[@]} launcher objects, no trap;" \
	"$(sed 's/^[^:]*: [^:]*: //' <<< "$program"); DT_HASH and the four entry names present"
echo "$objects" > "$OUT/check-objects.log"
