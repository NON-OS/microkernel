#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# haskell-test, chosen tests of the testsuite of the GHC release compiled
# ahead by the cross compiler userland/nonos_haskell/build.sh made in OUT
# (README.md):
#   bash userland/nonos_haskell/suite/build.sh [out-dir [arch]]
# tools/nonos_haskell/wrap.py writes each case of cases.txt as a module
# into OUT/test-suite/src, with Cases.hs, and pack.py the pack of the case
# list and the expected outputs, OUT/test-suite/haskell-test.pack; OUT/ghc
# compiles them, HaskellTest.hs, runner.c and pack.c (the pack carried
# inside) and links them with the threaded runtime into one program,
# -fPIC -pie, kept only as a static PIE with no loader named, relative
# relocations alone and every trap a function of the NONOS C library
# (tools/nonos-native-check). Output: OUT/test-suite/haskell-test, what
# that check printed beside it, and OUT/bin/haskell-test, stripped.
# HASKELL_TEST_CC links the same objects with another C compiler
# (suite/host.sh: the stock musl of the build machine) into
# OUT/test-suite/haskell-test-linux, with no check.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
OUT="$(cd "${1:-$ROOT/target/nonos_haskell}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
fail() { echo "nonos_haskell suite: $*" >&2; exit 1; }
GHC="$OUT/ghc"
[ -x "$GHC" ] || fail "no cross compiler in $OUT: run userland/nonos_haskell/build.sh first"
T="$OUT/test-suite"
S="$T/src"
# The NONOS program is a static PIE; the stock musl of host-cc links a
# static program at its fixed address, from the same Haskell objects. The
# runner is compiled on its own, with every warning an error: the C GHC
# writes of the cases holds labels it does not use.
link() { # PROGRAM [C compiler]
	local how=(-pie)
	[ -z "${2:-}" ] || how=(-pgmc "$2" -pgml "$2")
	(cd "$S" && "$GHC" -c -fPIC "${how[@]}" -optc-O2 -optc-std=c99 -optc-D_GNU_SOURCE -optc-Wall \
		-optc-Werror -I"$HERE" -I"$ROOT/userland/nonos_ruby/suite" -I"$ROOT/userland/nonos_perl/suite" \
		-optc-DHASKELL_TEST_PACK="\"$T/haskell-test.pack\"" runner.c pack.c &&
		"$GHC" -threaded -no-hs-main -fPIC "${how[@]}" -optl-Wl,--gc-sections -O0 -i. \
		-o "$1" HaskellTest.hs runner.o pack.o) >> "$S/compile.log" 2>&1 ||
		{ tail -n 30 "$S/compile.log" >&2; fail "$1 did not build"; }
}
if [ -n "${HASKELL_TEST_CC:-}" ]; then
	[ -f "$S/HaskellTest.o" ] || fail "no objects in $S: run suite/build.sh first"
	link "$T/haskell-test-linux" "$HASKELL_TEST_CC"
	echo "$T/haskell-test-linux"
	exit 0
fi
TREE="$(cd "$ROOT/tools" && python3 -m nonos_haskell "$ROOT/target/haskell" --cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
rm -rf "$S" "$T/haskell-test"
mkdir -p "$S" "$OUT/bin"
(cd "$ROOT/tools" && python3 -m nonos_haskell.pack "$T/haskell-test.pack" --tree "$TREE" --suite "$HERE" &&
	python3 -m nonos_haskell.wrap "$TREE" "$S") > "$T/pack.log"
cp "$HERE/HaskellTest.hs" "$HERE/runner.c" "$HERE/pack.c" "$S/"
: > "$S/compile.log"
link "$T/haskell-test"
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$T/haskell-test" "$MUSL" > "$T/native" ||
	fail "haskell-test is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/haskell-test" "$T/haskell-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$OUT/bin/haskell-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "haskell-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_haskell suite: $OUT/bin/haskell-test for $ARCH, $size bytes, $(wc -c < "$T/haskell-test.pack") of them carried files; $(cat "$T/native")"
