#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# check-native.sh on a made tree laid out as build-node.sh lays out its own,
# with no node built: native/ and trap.c compiled by nonos-cc into a static
# library of the target, a libuv.a and a node linked from them, with the
# config.gypi of a jitless configure.
#   userland/nonos_node/test/check-native-test.sh NONOS_MUSL WORK
# The tree passes; each of these is refused: an archive member that traps
# by itself, a node linked for the build machine, a configure with Turbofan,
# and a node that holds the SIGSEGV handler for WebAssembly.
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
for f in v8 uv main; do "$CC" -O2 -c "$HERE/native/$f.c" -o "$OBJ/$f.o"; done
"$CC" -O2 -DFIXTURE_HANDLER -c "$HERE/native/main.c" -o "$OBJ/main-handler.o"
"$CC" -O1 -c "$HERE/trap.c" -o "$OBJ/trap.o"

make_tree() { # TRAP TURBOFAN MAIN LINK: a tree under WORK/out.
	local out="$WORK/out" lib members
	local target="$out/src/out/Release/obj.target"
	rm -rf "$out"
	mkdir -p "$target/tools/v8_gypfiles" "$out/uv"
	lib="$target/tools/v8_gypfiles/libv8_base_without_compiler.a"
	members=("$OBJ/v8.o")
	[ "$1" = trap ] && members+=("$OBJ/trap.o")
	llvm-ar rc "$lib" "${members[@]}"
	llvm-ar rc "$out/uv/libuv.a" "$OBJ/uv.o"
	if [ "$4" = nonos ]; then
		"$CC" -o "$out/node" "$OBJ/$3.o" "$lib" "$out/uv/libuv.a"
	else
		clang -fuse-ld=lld -o "$out/node" "$OBJ/$3.o" "$lib" "$out/uv/libuv.a"
	fi
	printf '# configure of the fixture\n{ "variables": { "v8_jitless": 1, "v8_enable_sparkplug": 0,
	"v8_enable_maglev": 0, "v8_enable_turbofan": %s, "v8_enable_webassembly": 0 } }\n' "$2" \
		> "$out/src/config.gypi"
}
check() { NONOS_MUSL="$MUSL" NONOS_UV="$WORK/out/uv" bash "$CHECK" "$WORK/out" x86_64; }
refused() { # WHY: check-native.sh must fail on the tree, naming WHY.
	if check > "$WORK/refusal" 2>&1; then fail "taken: $1"; fi
	grep -q "$1" "$WORK/refusal" || { cat "$WORK/refusal" >&2; fail "refused, but not for: $1"; }
}

make_tree none 0 main nonos
passed="$(check)" || fail "the made tree is refused"
make_tree trap 0 main nonos
refused "an object traps by itself"
make_tree none 0 main host
refused "node is not native"
make_tree none 1 main nonos
refused "v8_enable_turbofan=1"
make_tree none 0 main-handler nonos
refused "leaves out: TrapWebAssemblyOrContinue"
echo "check-native-test: the made tree passes ($passed); a trapping member, a node linked for" \
	"the build machine, Turbofan configured and the WebAssembly fault handler are each refused"
