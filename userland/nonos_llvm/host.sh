#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The table generators of the pinned LLVM, built for the build machine: the
# cross build of userland/nonos_llvm/build.sh runs them and never builds
# them for NONOS. Only llvm-min-tblgen, llvm-tblgen and clang-tblgen are
# built, from the same source tree the cross build reads.
#
#   userland/nonos_llvm/host.sh SRC OUT
# SRC is the unpacked LLVM tree (llvm/, clang/, cmake/); OUT gets bin/ with
# the three programs. JOBS bounds the parallel compiles. A finished OUT is
# kept: the three programs are its mark.
set -euo pipefail
[ $# -eq 2 ] || { echo "usage: host.sh SRC OUT" >&2; exit 2; }
SRC="$(cd "$1" && pwd)"
mkdir -p "$2"
OUT="$(cd "$2" && pwd)"
TOOLS=(llvm-min-tblgen llvm-tblgen clang-tblgen)
whole=1
for t in "${TOOLS[@]}"; do [ -x "$OUT/bin/$t" ] || whole=0; done
[ $whole = 1 ] && exit 0
# The build machine compiler, as the CC of a nix shell may be gcc; HOST_CC
# and HOST_CXX name another.
cmake -G Ninja -S "$SRC/llvm" -B "$OUT" \
	-DCMAKE_BUILD_TYPE=Release \
	-DCMAKE_C_COMPILER="${HOST_CC:-clang}" -DCMAKE_CXX_COMPILER="${HOST_CXX:-clang++}" \
	-DLLVM_ENABLE_PROJECTS=clang \
	-DLLVM_TARGETS_TO_BUILD="X86;AArch64" \
	-DLLVM_INCLUDE_TESTS=OFF -DLLVM_INCLUDE_BENCHMARKS=OFF -DLLVM_INCLUDE_EXAMPLES=OFF \
	-DLLVM_INCLUDE_DOCS=OFF -DCLANG_INCLUDE_TESTS=OFF -DCLANG_INCLUDE_DOCS=OFF \
	-DLLVM_ENABLE_ZLIB=OFF -DLLVM_ENABLE_ZSTD=OFF -DLLVM_ENABLE_LIBXML2=OFF \
	-DLLVM_ENABLE_TERMINFO=OFF -DLLVM_ENABLE_LIBEDIT=OFF -DLLVM_ENABLE_BINDINGS=OFF \
	> "$OUT/configure.log" 2>&1 || { tail -30 "$OUT/configure.log"; exit 1; }
ninja -C "$OUT" ${JOBS:+-j"$JOBS"} "${TOOLS[@]}" > "$OUT/build.log" 2>&1 \
	|| { tail -30 "$OUT/build.log"; exit 1; }
for t in "${TOOLS[@]}"; do [ -x "$OUT/bin/$t" ] || { echo "host.sh: no $t" >&2; exit 1; }; done
