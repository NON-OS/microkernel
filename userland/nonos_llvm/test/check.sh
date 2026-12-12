#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The ELF check of cc-test (cc/elf.c) on programs of known shape, built on
# the build machine: a static PIE of the NONOS C library passes; the IFUNC
# relocations of a glibc static PIE fail it unless admitted; a PIE that
# names a loader, and a program that is not position independent, fail.
#
#   userland/nonos_llvm/test/check.sh NONOS_MUSL OUT
# NONOS_MUSL is the out directory of userland/nonos_musl/build.sh (its
# nonos-cc); CC names the clang of the build machine (default clang).
set -euo pipefail
[ $# -eq 2 ] || { echo "usage: check.sh NONOS_MUSL OUT" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
MUSL="$(cd "$1" && pwd)"
mkdir -p "$2"
OUT="$(cd "$2" && pwd)"
CC="${CC:-clang}"
"$CC" -O2 -I "$HERE/../cc" -o "$OUT/elf-probe" "$HERE/elf_probe.c" "$HERE/../cc/elf.c"
"$MUSL/nonos-cc" -O2 -o "$OUT/nonos-hello" "$HERE/hello.c"
"$CC" -O2 -static-pie -fPIE -o "$OUT/glibc-static-pie" "$HERE/hello.c"
"$CC" -O2 -pie -fPIE -o "$OUT/dynamic-pie" "$HERE/hello.c"
"$CC" -O2 -fno-PIE -static -o "$OUT/static" "$HERE/hello.c"
fails=0
expect() {
	local want="$1" file="$2" ifunc="$3" got
	got="$(env ${ifunc:+IFUNC=1} "$OUT/elf-probe" "$OUT/$file" || true)"
	if [ "${got%% *}" = "$want" ]; then
		echo "ok   $file${ifunc:+ (ifunc admitted)}: $got"
	else
		echo "FAIL $file${ifunc:+ (ifunc admitted)}: $got, wanted $want"
		fails=$((fails + 1))
	fi
}
expect PASS nonos-hello ""
expect FAIL glibc-static-pie ""
expect PASS glibc-static-pie 1
expect FAIL dynamic-pie 1
expect FAIL static ""
[ "$fails" = 0 ] && echo "check.sh: 5 of 5 as expected" || { echo "check.sh: $fails wrong" >&2; exit 1; }
