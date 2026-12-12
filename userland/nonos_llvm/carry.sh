#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The toolchain as it is carried on NONOS, every path relative to the bin
# directory the driver config reads as <CFGDIR>:
#
#   bin/clang, bin/ld.lld            stripped
#   bin/x86_64-nonos-user.cfg        the driver config
#   lib/clang/21/include             the clang resource headers
#   nonos/x86_64/usr/include         the C library and libc++ headers
#   nonos/x86_64/usr/lib             crt1.o, crti.o, crtn.o, libc.a,
#                                    libc++.a, libc++abi.a, libunwind.a,
#                                    libclang_rt.builtins.a
#
#   userland/nonos_llvm/carry.sh BUILD NONOS_MUSL NONOS_LIBCXX OUT
# The builtins are NONOS_RT, or found as nonos-cc finds them; without them
# the layout is refused, as a program that needs them would not link.
set -euo pipefail
[ $# -eq 4 ] || { echo "usage: carry.sh BUILD NONOS_MUSL NONOS_LIBCXX OUT" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
B="$1" MUSL="$2" CXX="$3" OUT="$4"
rt="${NONOS_RT:-$(clang --target=x86_64-unknown-linux-musl -print-libgcc-file-name 2>/dev/null || true)}"
[ -f "$rt" ] || rt="$MUSL/sysroot/lib/libnonos_c_rt.a"
[ -f "$rt" ] || { echo "carry.sh: no compiler-rt builtins (NONOS_RT)" >&2; exit 1; }
bash "$HERE/../../tools/nonos-native-check" objects x86_64 "$rt"
rm -rf "$OUT"
SYS="$OUT/nonos/x86_64/usr"
mkdir -p "$OUT/bin" "$OUT/lib" "$SYS/lib"
llvm-strip -o "$OUT/bin/clang" "$B/bin/clang"
llvm-strip -o "$OUT/bin/ld.lld" "$B/bin/lld"
cp "$HERE/x86_64-nonos-user.cfg" "$OUT/bin/"
cp -R "$B/lib/clang" "$OUT/lib/"
cp -R "$CXX/sysroot/include" "$SYS/include"
for f in crt1.o crti.o crtn.o libc.a libc++.a libc++abi.a libunwind.a; do
	cp "$CXX/sysroot/lib/$f" "$SYS/lib/"
done
cp "$rt" "$SYS/lib/libclang_rt.builtins.a"
echo "carry.sh: $OUT, $(find "$OUT" -type f | wc -l) files"
