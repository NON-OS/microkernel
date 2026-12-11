#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# ProgramSymbols, the symbol lookup patch 0003 adds to HotSpot, run on this
# Linux host without the JDK:
#   userland/nonos_java/test/symbols.sh WORK
# The two files the patch adds are taken from it as they are, compiled with
# symbols/ standing in for the two HotSpot headers they include, and linked
# with symbols/main.cpp as the launcher is linked: a static PIE with every
# global symbol exported and a DT_HASH table. The C library is the stock
# musl of the release userland/nonos_musl pins, built for this host by
# userland/nonos_lua/test/host-musl.sh: the lookup reads the program
# headers through dl_iterate_phdr of that library, as on NONOS, where the
# start code passes AT_PHDR. A prediction from a Linux host, not a run on NONOS.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ $# -eq 1 ] || { echo "usage: symbols.sh WORK" >&2; exit 2; }
mkdir -p "$1"
WORK="$(cd "$1" && pwd)"
HOSTCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "$WORK/musl")"
S="$(dirname "$HOSTCC")/sysroot"
mkdir -p "$WORK/src"
for f in programSymbols_linux.hpp programSymbols_linux.cpp; do
	(cd "$ROOT/tools" && python3 -c '
import sys
from nonos_java.series import added_lines, parts, series
for _, text in series():
    for path, diff, added in parts(text):
        if added and path.endswith("/" + sys.argv[1]):
            print("\n".join(added_lines(diff)))
' "$f") > "$WORK/src/$f"
	[ -s "$WORK/src/$f" ] || { echo "symbols.sh: no $f in the series" >&2; exit 1; }
done
FLAGS=(--target=x86_64-unknown-linux-musl -nostdinc -nostdinc++ -isystem "$S/include"
	-isystem "$(clang -print-resource-dir)/include" -I "$HERE/symbols" -I "$WORK/src"
	-std=c++17 -O2 -fPIE -fno-exceptions -fno-rtti -Wall -Wextra -Werror)
for f in "$WORK/src/programSymbols_linux.cpp" "$HERE/symbols/main.cpp"; do
	clang++ "${FLAGS[@]}" -Wno-unused-parameter -c "$f" -o "$WORK/$(basename "${f%.cpp}").o"
done
clang++ --target=x86_64-unknown-linux-musl -nostdlib -static-pie -fuse-ld=lld \
	-Wl,--no-dynamic-linker -Wl,--export-dynamic -Wl,--hash-style=both \
	"$S/lib/rcrt1.o" "$S/lib/crti.o" "$WORK/programSymbols_linux.o" "$WORK/main.o" \
	"$S/lib/libc.a" "$S/lib/crtn.o" -o "$WORK/symbols"
"$WORK/symbols"
