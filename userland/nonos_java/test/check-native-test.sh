#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# check-native.sh on a made build tree laid out as build.sh lays out its
# own, with no JDK built: fixture/ compiled by nonos-cc into a libjvm.a of
# the Zero VM, a native library archive, a libffi.a and a launcher object,
# linked as the static launcher is linked and installed as jdk/bin/java.
#   userland/nonos_java/test/check-native-test.sh NONOS_MUSL WORK
# The tree passes; each of these is refused: an archive member that traps
# by itself, a libffi.a member that does, a libjvm.a of the server VM, a
# bin/java that is not the launcher, a link with no DT_HASH, and a link
# that exports no name.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
[ $# -eq 2 ] || { echo "usage: check-native-test.sh NONOS_MUSL WORK" >&2; exit 2; }
MUSL="$(cd "$1" && pwd)"
mkdir -p "$2"
WORK="$(cd "$2" && pwd)"
CC="$MUSL/nonos-cc"
CHECK="$HERE/../check-native.sh"
fail() { echo "check-native-test: $*" >&2; exit 1; }
OBJ="$WORK/obj"
rm -rf "$OBJ" "$WORK/out"
mkdir -p "$OBJ"
for f in vm lib ffi launcher trap; do "$CC" -O2 -c "$HERE/fixture/$f.c" -o "$OBJ/$f.o"; done

make_tree() { # HASH_STYLE EXPORT TRAP [VARIANT]: a build tree under WORK/out.
	local B="$WORK/out/build" libs ffi=("$OBJ/ffi.o")
	local JVM="$B/hotspot/variant-${4:-zero}/libjvm/objs/static/libjvm.a" FFI="$WORK/out/libffi/lib/libffi.a"
	rm -rf "$WORK/out"
	mkdir -p "$(dirname "$JVM")" "$(dirname "$FFI")" "$B/support/native/java.base/libjava/static" \
		"$B/support/static-native/launcher" "$WORK/out/jdk/bin"
	llvm-ar rc "$JVM" "$OBJ/vm.o"
	libs=("$OBJ/lib.o")
	[ "$3" = trap ] && libs+=("$OBJ/trap.o")
	[ "$3" = ffitrap ] && ffi+=("$OBJ/trap.o")
	llvm-ar rc "$B/support/native/java.base/libjava/static/libjava.a" "${libs[@]}"
	llvm-ar rc "$FFI" "${ffi[@]}"
	cp "$OBJ/launcher.o" "$B/support/static-native/launcher/main.o"
	"$CC" -o "$B/support/static-native/launcher/java" "$OBJ/launcher.o" -Wl,--hash-style="$1" $2 \
		-Wl,--whole-archive "$JVM" "$B/support/native/java.base/libjava/static/libjava.a" \
		-Wl,--no-whole-archive "$FFI"
	cp "$B/support/static-native/launcher/java" "$WORK/out/jdk/bin/java"
}
refused() { # WHY: check-native.sh must fail on the tree, naming WHY.
	if NONOS_MUSL="$MUSL" bash "$CHECK" "$WORK/out" > "$WORK/refusal" 2>&1; then
		fail "taken: $1"
	fi
	grep -q "$1" "$WORK/refusal" || { cat "$WORK/refusal" >&2; fail "refused, but not for: $1"; }
}

make_tree both -Wl,--export-dynamic none
passed="$(NONOS_MUSL="$MUSL" bash "$CHECK" "$WORK/out")" || fail "the made tree is refused"
make_tree both -Wl,--export-dynamic trap
refused "an object traps by itself"
make_tree both -Wl,--export-dynamic ffitrap
refused "an object traps by itself"
make_tree both -Wl,--export-dynamic none server
refused "not of the Zero VM"
make_tree both -Wl,--export-dynamic none
printf 'x' >> "$WORK/out/jdk/bin/java"
refused "is not the static launcher"
make_tree gnu -Wl,--export-dynamic none
refused "no DT_HASH"
make_tree both "" none
refused "is not exported"
echo "check-native-test: the made tree passes ($passed); a trapping member, a trapping libffi.a" \
	"member, a server libjvm.a, another bin/java, no DT_HASH and no exported name are each refused"
