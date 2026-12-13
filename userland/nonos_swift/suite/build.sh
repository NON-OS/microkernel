#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# swift-embedded-test, the executable tests of test/embedded of the pinned
# Swift source that cases.txt runs, compiled ahead into one NONOS program
# (README.md):
#   bash userland/nonos_swift/suite/build.sh [out-dir]   (default target/nonos_swift)
# tools/nonos_swift/gen.py holds cases.txt to the list select.py makes of
# $NONOS_SWIFT_SRC and writes OUT/suite/cases.c and compile.txt; each run
# line is compiled by ../swiftc.sh with the flags of its build as a module
# tN of its own whose main is swift_case_N, and llvm-objcopy makes every
# symbol it defines but swift_case_N local: each module carries its own copy
# of the runtime and standard library code, compiled with its own flags
# (-Onone, -O, -Osize and the rest), and no case runs a copy of another.
# nonos-cc links them with runner.c, cases.c, the helpers of
# test/embedded/Inputs/print.c and the Unicode data tables. The program is
# kept only as a static PIE with relative relocations alone and every trap
# a function of the NONOS C library (tools/nonos-native-check), and only
# under the 16 MiB the kernel loads. Output: OUT/suite/swift-embedded-test,
# what that check printed beside it, and OUT/bin/swift-embedded-test,
# stripped. SWIFT_TEST_CC links the same objects with another C compiler
# (host.sh: the stock musl of the build machine) into
# OUT/suite/swift-embedded-test-linux, with no check; NONOS_MUSL, the built
# NONOS C library (default target/nonos_musl), is read only without it.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
mkdir -p "${1:-$ROOT/target/nonos_swift}"
OUT="$(cd "${1:-$ROOT/target/nonos_swift}" && pwd)"
fail() { echo "nonos_swift suite: $*" >&2; exit 1; }
. "$HERE/../swift.sh"
S="$OUT/suite"
link() { # PROGRAM C-COMPILER
	"$2" -O2 -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror -I"$HERE" -I"$ROOT/userland/nonos_perl/suite" \
		-c "$HERE/runner.c" -o "$S/runner.o" &&
		"$2" -O2 -Werror -I"$HERE" -c "$S/cases.c" -o "$S/cases.o" &&
		"$2" -O2 -c "$NONOS_SWIFT_SRC/test/embedded/Inputs/print.c" -o "$S/print.o" &&
		"$2" -o "$1" "$S/runner.o" "$S/cases.o" "$S/print.o" "$S"/obj/*.o "$SWIFT_TABLES"
}
if [ -n "${SWIFT_TEST_CC:-}" ]; then
	[ -f "$S/cases.c" ] || fail "no objects in $S: run suite/build.sh first"
	link "$S/swift-embedded-test-linux" "$SWIFT_TEST_CC" >> "$S/compile.log" 2>&1 ||
		{ tail -n 30 "$S/compile.log" >&2; fail "the Linux reference did not link"; }
	echo "$S/swift-embedded-test-linux"
	exit 0
fi
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)" || fail "no NONOS C library: set NONOS_MUSL"
rm -rf "$S"
mkdir -p "$S/obj" "$OUT/bin"
(cd "$ROOT/tools" && python3 -m nonos_swift.gen "$NONOS_SWIFT_SRC" "$HERE/cases.txt" "$S") >&2
: > "$S/compile.log"
while IFS=$'\t' read -r i name flags; do
	# shellcheck disable=SC2086 # the flags of the test, one word each
	bash "$HERE/../swiftc.sh" "$S/obj/$i.o" "$NONOS_SWIFT_SRC/test/embedded/$name" \
		-module-name "t$i" -entry-point-function-name "swift_case_$i" $flags >> "$S/compile.log" 2>&1 &&
		llvm-objcopy --keep-global-symbol="swift_case_$i" "$S/obj/$i.o" >> "$S/compile.log" 2>&1 ||
		{ tail -n 30 "$S/compile.log" >&2; fail "$name did not compile"; }
done < "$S/compile.txt"
link "$S/swift-embedded-test" "$MUSL/nonos-cc" >> "$S/compile.log" 2>&1 ||
	{ tail -n 30 "$S/compile.log" >&2; fail "swift-embedded-test did not link"; }
bash "$ROOT/tools/nonos-native-check" program x86_64 "$S/swift-embedded-test" "$MUSL" > "$S/native" ||
	fail "swift-embedded-test is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/swift-embedded-test" "$S/swift-embedded-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs).
size="$(wc -c < "$OUT/bin/swift-embedded-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "swift-embedded-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_swift suite: $OUT/bin/swift-embedded-test, Swift $SWIFT_VERSION, $size bytes; $(cat "$S/native")"
