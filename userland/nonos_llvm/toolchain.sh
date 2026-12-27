#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# clang and ld.lld of the pinned LLVM for the x86_64 NONOS user target, the
# part of the build that cc-test does not reach: the table generators for
# the build machine (host.sh), the cross build of clang and lld without
# cc-test (cross.sh with no pack), every archive and both programs held to
# nonos-native-check, and the layout carried on NONOS (carry.sh). It keeps
# what a build of cc-test links against, so build.sh compiles only the
# files of cc/ once a toolchain is whole, and an edit there or under test/
# rebuilds none of this.
#
#   userland/nonos_llvm/toolchain.sh [out-dir]   (default target/nonos_llvm)
#
# The inputs are those of build.sh (NONOS_MUSL, NONOS_LIBCXX,
# NONOS_SRC_CACHE, JOBS, NONOS_RT). The toolchain is written to
# NONOS_LLVM_TOOLCHAIN, by default OUT/toolchain:
#   llvm/          the carried layout
#   host/bin/      the three table generators
#   lib/           every archive of the cross build
#   gen/           what the cross build generated before compiling (the
#                  .inc, .def and .h files), at their paths in it
#   clang.native, lld.native   what nonos-native-check found in each program
#   whole          written last, naming the C library and libc++ it is built on
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
fail() { echo "nonos_llvm: $*" >&2; exit 1; }
mkdir -p "${1:-$ROOT/target/nonos_llvm}"
OUT="$(cd "${1:-$ROOT/target/nonos_llvm}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
CXX="$(cd "${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx}" && pwd)"
[ -x "$MUSL/nonos-cc" ] || fail "no $MUSL/nonos-cc: run userland/nonos_musl/build.sh first"
[ -x "$CXX/nonos-c++" ] || fail "no $CXX/nonos-c++: run userland/nonos_libcxx/build.sh first"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
CHECK="$ROOT/tools/nonos-native-check"
TC="${NONOS_LLVM_TOOLCHAIN:-$OUT/toolchain}"

SRC="$(bash "$HERE/source.sh" "$CACHE" "$OUT")"
bash "$HERE/host.sh" "$SRC" "$OUT/host"
B="$OUT/build"
bash "$HERE/cross.sh" "$SRC" "$B" "$OUT/host" "$MUSL" "$CXX" ""
: > "$B/build.log"
ninja -C "$B" ${JOBS:+-j"$JOBS"} clang lld clang-resource-headers >> "$B/build.log" 2>&1 \
	|| { tail -40 "$B/build.log"; fail "ninja clang lld"; }
# Every archive of the build and both programs: no object traps by itself,
# and each program is a static PIE of the NONOS C library alone.
bash "$CHECK" objects x86_64 "$B"/lib/*.a || fail "an archive traps by itself"
mkdir -p "$TC"
rm -rf "${TC:?}/llvm" "${TC:?}/host" "${TC:?}/lib" "${TC:?}/gen" "${TC:?}/whole"
bash "$CHECK" program x86_64 "$B/bin/clang" "$MUSL" > "$TC/clang.native" || fail "clang is not native"
bash "$CHECK" program x86_64 "$B/bin/lld" "$MUSL" > "$TC/lld.native" || fail "lld is not native"
bash "$HERE/carry.sh" "$B" "$MUSL" "$CXX" "$TC/llvm"
mkdir -p "$TC/host/bin" "$TC/lib" "$TC/gen"
for t in llvm-min-tblgen llvm-tblgen clang-tblgen; do cp "$OUT/host/bin/$t" "$TC/host/bin/"; done
cp "$B"/lib/*.a "$TC/lib/"
(cd "$B" && find . -name CMakeFiles -prune -o -type f \( -name '*.inc' -o -name '*.def' -o -name '*.h' \) -print \
	| while IFS= read -r f; do mkdir -p "$TC/gen/${f%/*}" && cp "$f" "$TC/gen/$f"; done)
printf '%s\n%s\n' "$MUSL" "$CXX" > "$TC/whole"
echo "nonos_llvm: toolchain in $TC, $(find "$TC/lib" -name '*.a' | wc -l | tr -d ' ') archives"
