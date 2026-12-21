#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# flang-rt, the runtime of the Fortran code of R, for NONOS_R_ARCH-nonos-user
# (x86_64, the default, or aarch64):
# C++ over the NONOS C library and userland/nonos_libcxx, from the source
# of the flang that compiles R ($NONOS_FLANG_RT_SRC, the src of
# pins.llvm.flang-rt; flang.sh holds the two to one version).
#   bash userland/nonos_r/flang-rt.sh OUT
# NONOS_MUSL and NONOS_LIBCXX name the built C library and C++ runtime
# (default target/nonos_musl and target/nonos_libcxx). Static only, JOBS
# (default 2) at a time. Output: OUT/libflang_rt.runtime.a, held to
# tools/nonos-native-check objects of that machine (OUT/native).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
[ "$#" -eq 1 ] || { echo "usage: flang-rt.sh OUT" >&2; exit 2; }
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
CXXRT="$(cd "${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx}" && pwd)"
JOBS="${JOBS:-2}"
fail() { echo "nonos_r flang-rt: $*" >&2; exit 1; }
A="${NONOS_R_ARCH:-x86_64}"
. "$HERE/flang.sh"
[ -x "$MUSL/nonos-cc" ] || fail "no $MUSL/nonos-cc: run userland/nonos_musl/build.sh first"
[ -x "$CXXRT/nonos-c++" ] || fail "no $CXXRT/nonos-c++: run userland/nonos_libcxx/build.sh first"
LIB="$OUT/libflang_rt.runtime.a"
if [ ! -f "$LIB" ]; then
	B="$OUT/build"
	rm -rf "$B"
	# A cross build: no program it makes is run, and the try-compiles link
	# nothing. The Fortran compiler is named for the project to configure;
	# the runtime itself is C++ alone. FindBacktrace would find execinfo.h
	# of the build machine; the NONOS C library has none.
	"${NONOS_CMAKE:-cmake}" -G Ninja -S "$NONOS_FLANG_RT_SRC/runtimes" -B "$B" \
		-DLLVM_ENABLE_RUNTIMES=flang-rt \
		-DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR="$A" \
		-DCMAKE_TRY_COMPILE_TARGET_TYPE=STATIC_LIBRARY \
		-DCMAKE_C_COMPILER="$MUSL/nonos-cc" -DCMAKE_CXX_COMPILER="$CXXRT/nonos-c++" \
		-DCMAKE_Fortran_COMPILER="$NONOS_FLANG" \
		-DCMAKE_Fortran_FLAGS="--target=$A-unknown-linux-musl" \
		-DCMAKE_AR="$(command -v llvm-ar)" -DCMAKE_RANLIB="$(command -v llvm-ranlib)" \
		-DLLVM_DEFAULT_TARGET_TRIPLE="$A-unknown-linux-musl" \
		-DLLVM_INCLUDE_TESTS=OFF -DFLANG_RT_INCLUDE_TESTS=OFF \
		-DFLANG_RT_ENABLE_STATIC=ON -DFLANG_RT_ENABLE_SHARED=OFF \
		-DCMAKE_DISABLE_FIND_PACKAGE_Backtrace=ON \
		> "$OUT/configure.log" 2>&1 || { tail -n 30 "$OUT/configure.log" >&2; fail "cmake failed"; }
	nice -n 10 ninja -C "$B" -j"$JOBS" flang_rt.runtime.static > "$OUT/build.log" 2>&1 ||
		{ tail -n 30 "$OUT/build.log" >&2; fail "the build failed"; }
	built="$(find "$B" -name libflang_rt.runtime.a -type f | head -n 1)"
	[ -n "$built" ] || fail "the build made no libflang_rt.runtime.a"
	cp "$built" "$LIB.part"
	mv "$LIB.part" "$LIB"
fi
bash "$ROOT/tools/nonos-native-check" objects "$A" "$LIB" > "$OUT/native"
echo "nonos_r flang-rt: $LIB for $A by flang $FLANG_VERSION; $(cat "$OUT/native")"
