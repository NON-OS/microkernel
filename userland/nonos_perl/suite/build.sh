#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# perl-test, the NONOS perl with chosen files of its test suite carried
# inside (README.md), from the build userland/nonos_perl/build.sh made in
# OUT:
#   bash userland/nonos_perl/suite/build.sh [out-dir [arch]]
# The pack of the carried files (tools/nonos_perl/pack.py), taken from the
# build tree, is written to OUT/test-suite/perl-test.pack; the program is
# linked in the build tree with the compiler and libraries of `perl`
# (perl-test.mk), and kept only as a static PIE with no loader named,
# relative relocations alone and every trap a function of the NONOS C
# library (tools/nonos-native-check). Output: OUT/test-suite/perl-test,
# what that check printed beside it, and OUT/bin/perl-test, stripped.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_perl suite: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_perl$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
fail() { echo "nonos_perl suite: $*" >&2; exit 1; }
grep -qx "archname='$ARCH-linux'" "$OUT/build/config.sh" 2>/dev/null ||
	fail "$OUT is not a Perl build for $ARCH: run userland/nonos_perl/build.sh first"
[ -x "$OUT/build/perl" ] || fail "no $OUT/build/perl: the build did not end"

T="$OUT/test-suite"
mkdir -p "$T" "$OUT/bin"
rm -f "$T/perl-test" "$T"/*.o "$T/perlxsi.c"
(cd "$ROOT/tools" && python3 -m nonos_perl.pack "$T/perl-test.pack" --build "$OUT/build" --suite "$HERE")
make -C "$OUT/build" -f makefile -f "$HERE/perl-test.mk" PERL_TEST_DIR="$T" "$T/perl-test" > "$T/make.log" 2>&1 ||
	{ tail -n 30 "$T/make.log" >&2; fail "perl-test did not link"; }
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$T/perl-test" "$MUSL" > "$T/native" ||
	fail "perl-test is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/perl-test" "$T/perl-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$OUT/bin/perl-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "perl-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_perl suite: $OUT/bin/perl-test for $ARCH, $size bytes, $(wc -c < "$T/perl-test.pack") of them carried files; $(cat "$T/native")"
