#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The C++ runtime for NONOS, checked on the build machine without running
# anything, so for x86_64 and aarch64 alike:
#   userland/nonos_libcxx/test/check-native.sh [nonos_libcxx-out [arch]]
# arch is x86_64 (the default, target/nonos_libcxx) or aarch64
# (target/nonos_libcxx-aarch64). libc++, libc++abi, libc++experimental and
# libunwind hold no trap into the kernel; native/program.cc, linked by
# nonos-c++, is a static PIE for that machine with no loader and only
# relative relocations, whose every trap is in a function of the NONOS C
# library; native/trap.cc, which traps by itself, is refused as an object
# and as a program. Running the program needs a booted image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_libcxx test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_libcxx$SUFFIX}" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_libcxx test: $*" >&2; exit 1; }
grep -q -- "--target=$ARCH-" "$OUT/nonos-c++" || fail "$OUT/nonos-c++ builds for another machine"

LIB="$OUT/sysroot/lib"
bash "$CHECK" objects "$ARCH" "$LIB/libc++.a" "$LIB/libc++abi.a" "$LIB/libc++experimental.a" "$LIB/libunwind.a" \
	> "$WORK/archives.log" || fail "the C++ runtime traps by itself"

# nonos-c++ links against the sysroot build.sh made, a copy of the C
# library with the C++ runtime added: that copy is what the traps are held to.
"$OUT/nonos-c++" -std=c++23 -O2 "$HERE/native/program.cc" -o "$WORK/program"
bash "$CHECK" program "$ARCH" "$WORK/program" "$OUT" --pins "$WORK/pins" > "$WORK/program.log" ||
	fail "native/program.cc is not native"
bash "$CHECK" pins "$ARCH" "$WORK/program" "$WORK/pins" > /dev/null || fail "the pin table of native/program.cc is refused"

# A program that traps by itself is refused, as an object and once linked.
"$OUT/nonos-c++" -std=c++23 -O2 -c "$HERE/native/trap.cc" -o "$WORK/trap.o"
"$OUT/nonos-c++" "$WORK/trap.o" -o "$WORK/trap"
for refused in "objects $ARCH $WORK/trap.o" "program $ARCH $WORK/trap $OUT"; do
	# shellcheck disable=SC2086
	if bash "$CHECK" $refused > /dev/null 2> "$WORK/trap.log"; then
		fail "trap.cc was taken as native ($refused)"
	fi
	grep -q "traps into the kernel itself.* own_trap" "$WORK/trap.log" ||
		{ cat "$WORK/trap.log" >&2; fail "trap.cc refused for another reason"; }
done
echo "nonos_libcxx test $ARCH: 4 archives hold no trap; $(sed 's/^[^:]*: [^:]*: //' "$WORK/program.log"); trap.cc refused twice"
