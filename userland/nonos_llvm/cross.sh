#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The CMake configuration of the cross build: clang and lld of the pinned
# LLVM for the NONOS user target, every object compiled and every program
# linked by nonos-cc and nonos-c++ (static PIEs on the NONOS C library and
# libc++ of userland/nonos_libcxx), the table generators taken from the
# build machine (host.sh), and cc-test (cc/) as an external project.
#
#   userland/nonos_llvm/cross.sh SRC BUILD HOST MUSL LIBCXX PACK
# SRC the patched LLVM tree, BUILD the build directory, HOST the out of
# host.sh, MUSL and LIBCXX the out directories of the C library and of
# libc++ (each holding its driver), PACK the pack cc-test will carry. An
# empty PACK configures clang and lld alone, without cc-test: the build of
# the toolchain (toolchain.sh), which no file of cc/ reaches.
#
# What is left out, and why: LLVM_ENABLE_PLUGINS and CLANG_PLUGIN_SUPPORT,
# as NONOS has no dynamic loader and no dlopen; every JIT and ORC user
# (lli, clang-repl, llvm-jitlink, llvm-rtdyld), as NONOS maps no page
# writable and executable and mprotect serves only PROT_NONE ranges
# (userland/nonos_musl/README.md); zlib, zstd, libxml2, libedit, curl and
# libpfm, none of them built for NONOS; backtraces, since the C library
# has no execinfo. Threads are on: the pthreads of the C library.
set -euo pipefail
[ $# -eq 6 ] || { echo "usage: cross.sh SRC BUILD HOST MUSL LIBCXX PACK" >&2; exit 2; }
SRC="$1" BUILD="$2" HOST="$3" MUSL="$4" CXX="$5" PACK="$6"
HERE="$(cd "$(dirname "$0")" && pwd)"
# x86_64 is the user target of the driver config; the AArch64 back end is
# built in, so the same clang also compiles for aarch64.
ARCH=x86_64
CC_TEST=()
[ -z "$PACK" ] || CC_TEST=(-DLLVM_EXTERNAL_PROJECTS=nonos_cc -DLLVM_EXTERNAL_NONOS_CC_SOURCE_DIR="$HERE/cc"
	-DCC_TEST_PACK="$PACK")
mkdir -p "$BUILD"
cmake -G Ninja -S "$SRC/llvm" -B "$BUILD" \
	-DCMAKE_BUILD_TYPE=MinSizeRel \
	-DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR=$ARCH \
	-DCMAKE_C_COMPILER="$MUSL/nonos-cc" -DCMAKE_CXX_COMPILER="$CXX/nonos-c++" \
	-DCMAKE_ASM_COMPILER="$MUSL/nonos-cc" \
	-DCMAKE_AR="$(command -v llvm-ar)" -DCMAKE_RANLIB="$(command -v llvm-ranlib)" \
	-DCMAKE_FIND_ROOT_PATH="$CXX/sysroot" -DCMAKE_FIND_ROOT_PATH_MODE_PROGRAM=NEVER \
	-DCMAKE_FIND_ROOT_PATH_MODE_LIBRARY=ONLY -DCMAKE_FIND_ROOT_PATH_MODE_INCLUDE=ONLY \
	-DLLVM_HOST_TRIPLE=$ARCH-unknown-linux-musl \
	-DLLVM_DEFAULT_TARGET_TRIPLE=$ARCH-nonos-user \
	-DLLVM_TARGETS_TO_BUILD="X86;AArch64" \
	-DLLVM_ENABLE_PROJECTS="clang;lld" \
	${CC_TEST[@]+"${CC_TEST[@]}"} \
	-DLLVM_NATIVE_TOOL_DIR="$HOST/bin" \
	-DLLVM_TABLEGEN="$HOST/bin/llvm-tblgen" -DCLANG_TABLEGEN="$HOST/bin/clang-tblgen" \
	-DLLVM_ENABLE_PIC=OFF -DLLVM_ENABLE_PLUGINS=OFF -DCLANG_PLUGIN_SUPPORT=OFF \
	-DLLVM_ENABLE_THREADS=ON \
	-DLLVM_TOOL_LLI_BUILD=OFF -DLLVM_TOOL_LLVM_JITLINK_BUILD=OFF -DLLVM_TOOL_LLVM_RTDYLD_BUILD=OFF \
	-DCLANG_TOOL_CLANG_REPL_BUILD=OFF \
	-DLLVM_ENABLE_ZLIB=OFF -DLLVM_ENABLE_ZSTD=OFF -DLLVM_ENABLE_LIBXML2=OFF \
	-DLLVM_ENABLE_LIBEDIT=OFF -DLLVM_ENABLE_CURL=OFF -DLLVM_ENABLE_HTTPLIB=OFF \
	-DLLVM_ENABLE_LIBPFM=OFF -DLLVM_ENABLE_BACKTRACES=OFF -DLLVM_ENABLE_CRASH_OVERRIDES=OFF \
	-DLLVM_ENABLE_BINDINGS=OFF -DLLVM_ENABLE_ASSERTIONS=OFF \
	-DLLVM_INCLUDE_TESTS=OFF -DLLVM_INCLUDE_BENCHMARKS=OFF -DLLVM_INCLUDE_EXAMPLES=OFF \
	-DLLVM_INCLUDE_DOCS=OFF -DCLANG_INCLUDE_TESTS=OFF -DCLANG_INCLUDE_DOCS=OFF \
	-DCLANG_ENABLE_STATIC_ANALYZER=OFF -DCLANG_ENABLE_OBJC_REWRITER=OFF \
	-DCLANG_DEFAULT_LINKER=lld -DCLANG_DEFAULT_CXX_STDLIB=libc++ \
	-DCLANG_DEFAULT_RTLIB=compiler-rt -DCLANG_DEFAULT_UNWINDLIB=libunwind \
	-DCMAKE_INSTALL_PREFIX="$BUILD/install" \
	> "$BUILD/configure.log" 2>&1 || { tail -40 "$BUILD/configure.log"; exit 1; }
