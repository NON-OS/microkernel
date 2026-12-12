#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# php-test, the NONOS php with chosen tests of its source tree carried
# inside (README.md), from the build userland/nonos_php/build.sh made in
# OUT:
#   bash userland/nonos_php/suite/build.sh [out-dir [arch]]
# The pack of the carried files (tools/nonos_php/pack.py), made from the
# pinned source tree, is written to OUT/test-suite/php-test.pack; the
# program is linked in the build tree with the compiler and libraries of
# `php` (php-test.mk), and kept only as a static PIE with no loader named,
# relative relocations alone and every trap a function of the NONOS C
# library (tools/nonos-native-check). Output: OUT/test-suite/php-test,
# what that check printed beside it, and OUT/bin/php-test, stripped.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_php suite: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_php$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
fail() { echo "nonos_php suite: $*" >&2; exit 1; }
[ "$(cat "$OUT/build/.nonos-arch" 2>/dev/null)" = "$ARCH" ] ||
	fail "$OUT is not a PHP build for $ARCH: run userland/nonos_php/build.sh first"
[ -f "$OUT/build/libs/libphp.a" ] || fail "no $OUT/build/libs/libphp.a: the build did not end"
TREE="$(cd "$ROOT/tools" && python3 -m nonos_php "$ROOT/target/php" --cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"

T="$OUT/test-suite"
mkdir -p "$T" "$OUT/bin"
rm -f "$T/php-test" "$T"/*.o
(cd "$ROOT/tools" && python3 -m nonos_php.pack "$T/php-test.pack" --tree "$TREE" --suite "$HERE")
make -C "$OUT/build" -f Makefile -f "$HERE/php-test.mk" PHP_TEST_DIR="$T" "$T/php-test" > "$T/make.log" 2>&1 ||
	{ tail -n 30 "$T/make.log" >&2; fail "php-test did not link"; }
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$T/php-test" "$MUSL" > "$T/native" ||
	fail "php-test is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/php-test" "$T/php-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$OUT/bin/php-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "php-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_php suite: $OUT/bin/php-test for $ARCH, $size bytes, $(wc -c < "$T/php-test.pack") of them carried files; $(cat "$T/native")"
