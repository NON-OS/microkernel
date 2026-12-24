#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Build clang and ld.lld of the pinned LLVM (tools/nonos_llvm/pins.py) for
# the x86_64 NONOS user target: static PIEs on the NONOS C library and
# libc++ of userland/nonos_libcxx, with the X86 and AArch64 back ends, the
# clang resource headers and the driver config, laid out as carry.sh makes
# it; then cc-test, which carries that layout and runs clang and ld.lld of
# this build in its own process (cc/, README.md).
#
#   userland/nonos_llvm/build.sh [out-dir]     (default target/nonos_llvm)
#
# It needs userland/nonos_musl/build.sh and userland/nonos_libcxx/build.sh
# for x86_64 (target/nonos_musl and target/nonos_libcxx, or NONOS_MUSL and
# NONOS_LIBCXX naming their out directories). NONOS_SRC_CACHE is where the
# pinned files are fetched (default target/src-cache), JOBS bounds the
# compiles. NONOS_RT names the compiler-rt builtins the toolchain carries,
# found as nonos-cc finds them.
# NONOS_LLVM_PROOF=1 builds only what proves the recipe: the configuration
# to a build.ninja, LLVMSupport and the objects of the driver patch and of
# cc-test, each held to nonos-native-check; nothing is linked or carried.
# Output: $OUT/llvm (the carried toolchain), $OUT/bin/cc-test and
# $OUT/sizes.txt, each stripped program against the image bound.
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
py() { (cd "$ROOT/tools" && python3 -m "$@"); }

# The pinned tarball held to its sha256 and unpacked without its tests,
# then the driver patch, once per unpacked tree.
SRC="$(py nonos_llvm llvm "$CACHE" "$OUT")"
if [ ! -f "$SRC/.nonos-patched" ]; then
	for p in "$HERE"/patches/*.patch; do patch -d "$SRC" -p1 -f -F 0 < "$p" > /dev/null; done
	touch "$SRC/.nonos-patched"
fi
bash "$HERE/host.sh" "$SRC" "$OUT/host"
B="$OUT/build"
PACK="$OUT/cc-test.pack"
bash "$HERE/cross.sh" "$SRC" "$B" "$OUT/host" "$MUSL" "$CXX" "$PACK"
nj() { ninja -C "$B" ${JOBS:+-j"$JOBS"} "$@" >> "$B/build.log" 2>&1 || { tail -40 "$B/build.log"; fail "ninja $*"; }; }
: > "$B/build.log"

if [ -n "${NONOS_LLVM_PROOF:-}" ]; then
	# Objects alone: ninja would build every library a target links before
	# any of its objects, so each object is compiled by its own command
	# once the generated headers are there.
	nj LLVMSupport intrinsics_gen omp_gen acc_gen target_parser_gen vt_gen clang-tablegen-targets
	OBJS=(tools/clang/lib/Driver/CMakeFiles/obj.clangDriver.dir/Driver.cpp.o
		tools/clang/lib/Driver/CMakeFiles/obj.clangDriver.dir/ToolChain.cpp.o)
	for f in runner.c tree.c mark.c steps.c steps_run.c child.c elf.c sqlite.c links.c drive.cpp; do OBJS+=("tools/nonos_cc/CMakeFiles/cc-test.dir/$f.o"); done
	for o in "${OBJS[@]}"; do
		(cd "$B" && mkdir -p "$(dirname "$o")" && eval "$(ninja -t commands "$o" | tail -n 1)") >> "$B/build.log" 2>&1 \
			|| { tail -40 "$B/build.log"; fail "$o did not compile"; }
	done
	bash "$CHECK" objects x86_64 "$B/lib/libLLVMSupport.a" "${OBJS[@]/#/$B/}" || fail "an object traps by itself"
	echo "nonos_llvm: proof of the recipe: libLLVMSupport.a and ${#OBJS[@]} objects, none trapping"
	exit 0
fi

nj clang lld clang-resource-headers
# Every archive of the build and both programs: no object traps by itself,
# and each program is a static PIE of the NONOS C library alone.
bash "$CHECK" objects x86_64 "$B"/lib/*.a || fail "an archive traps by itself"
bash "$CHECK" program x86_64 "$B/bin/clang" "$MUSL" > "$OUT/clang.native" || fail "clang is not native"
bash "$CHECK" program x86_64 "$B/bin/lld" "$MUSL" > "$OUT/lld.native" || fail "lld is not native"
bash "$HERE/carry.sh" "$B" "$MUSL" "$CXX" "$OUT/llvm"

# cc-test: the pack of the carried layout, the amalgamation, the test files
# and the libraries testfixture links (sqlite/build.sh, whose
# OUT/sqlite-suite/drive is the drive of the SQLite suite), then the program
# itself, held as clang is, but for the two functions of the development
# probe it links (--dev, the one in the tree).
py nonos_llvm sqlite "$CACHE" "$OUT/sqlite" > /dev/null
NONOS_MUSL="$MUSL" NONOS_SRC_CACHE="$CACHE" bash "$HERE/sqlite/build.sh" "$OUT/sqlite-suite" nonos
py nonos_llvm.pack "$PACK" --carried "$OUT/llvm" --sources "$OUT/sqlite" --test "$HERE/test" \
	--sqlite "$OUT/sqlite-suite"
nj cc-test
bash "$CHECK" program x86_64 "$B/bin/cc-test" "$MUSL" --dev > "$OUT/cc-test.native" || fail "cc-test is not native"
mkdir -p "$OUT/bin"
llvm-strip -o "$OUT/bin/cc-test" "$B/bin/cc-test"
rc=0
py nonos_llvm size "$ROOT" clang="$OUT/llvm/bin/clang" ld.lld="$OUT/llvm/bin/ld.lld" \
	cc-test="$OUT/bin/cc-test" > "$OUT/sizes.txt" || rc=$?
[ "$rc" = 0 ] || [ "$rc" = 3 ] || fail "sizes not measured"
cat "$OUT/sizes.txt" "$OUT/clang.native" "$OUT/lld.native" "$OUT/cc-test.native"
[ "$rc" = 0 ] || echo "nonos_llvm: over the image bound: no call loads these (adr/0006)"
