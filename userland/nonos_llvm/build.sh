#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Build clang and ld.lld of the pinned LLVM (tools/nonos_llvm/pins.py) for
# the x86_64 NONOS user target: static PIEs on the NONOS C library and
# libc++ of userland/nonos_libcxx, with the X86 and AArch64 back ends, the
# clang resource headers and the driver config, laid out as carry.sh makes
# it (toolchain.sh); then cc-test, which carries that layout and runs clang
# and ld.lld of this build in its own process (cc/, README.md).
#
#   userland/nonos_llvm/build.sh [out-dir]     (default target/nonos_llvm)
#
# It needs userland/nonos_musl/build.sh and userland/nonos_libcxx/build.sh
# for x86_64 (target/nonos_musl and target/nonos_libcxx, or NONOS_MUSL and
# NONOS_LIBCXX naming their out directories). NONOS_SRC_CACHE is where the
# pinned files are fetched (default target/src-cache), JOBS bounds the
# compiles. NONOS_RT names the compiler-rt builtins the toolchain carries,
# found as nonos-cc finds them.
# NONOS_LLVM_TOOLCHAIN names a toolchain toolchain.sh made, on the same C
# library and libc++: cc-test is built against it, and nothing of it again.
# Without it, the toolchain is OUT/toolchain, made first when it is not whole.
# NONOS_LLVM_PROOF=1 builds only what proves the recipe: the configuration
# to a build.ninja, LLVMSupport and the objects of the driver patch and of
# cc-test, each held to nonos-native-check; nothing is linked or carried.
# Output: $OUT/bin/cc-test and $OUT/sizes.txt, each stripped program
# against the image bound; the carried toolchain is in the toolchain, llvm/.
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

SRC="$(bash "$HERE/source.sh" "$CACHE" "$OUT")"
PACK="$OUT/cc-test.pack"
nj() { ninja -C "$B" ${JOBS:+-j"$JOBS"} "$@" >> "$B/build.log" 2>&1 || { tail -40 "$B/build.log"; fail "ninja $*"; }; }

if [ -n "${NONOS_LLVM_PROOF:-}" ]; then
	bash "$HERE/host.sh" "$SRC" "$OUT/host"
	B="$OUT/build"
	bash "$HERE/cross.sh" "$SRC" "$B" "$OUT/host" "$MUSL" "$CXX" "$PACK"
	: > "$B/build.log"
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

TC="${NONOS_LLVM_TOOLCHAIN:-}"
if [ -z "$TC" ]; then
	TC="$OUT/toolchain"
	[ -f "$TC/whole" ] || NONOS_LLVM_TOOLCHAIN="$TC" bash "$HERE/toolchain.sh" "$OUT"
fi
[ -f "$TC/whole" ] || fail "no whole toolchain in $TC: run userland/nonos_llvm/toolchain.sh"
[ "$(cat "$TC/whole")" = "$(printf '%s\n%s' "$MUSL" "$CXX")" ] \
	|| fail "the toolchain in $TC is built on another C library or libc++ than $MUSL and $CXX"

# The configuration of the cross build again, now with cc-test, and what
# the toolchain built put in place: the generated headers at their paths
# and every archive. ninja would first build every archive cc-test links,
# so each object of cc-test is compiled by the command the configuration
# gives it, and the program linked by its own.
B="$OUT/cc-build"
bash "$HERE/cross.sh" "$SRC" "$B" "$TC/host" "$MUSL" "$CXX" "$PACK"
: > "$B/build.log"
cp -R "$TC/gen/." "$B/"
chmod -R u+w "$B"
mkdir -p "$B/lib"
for a in "$TC"/lib/*.a; do ln -sf "$a" "$B/lib/"; done
step() { (cd "$B" && eval "$(ninja -t commands "$1" | tail -n 1)") >> "$B/build.log" 2>&1 \
	|| { tail -40 "$B/build.log"; fail "$1 was not built"; }; }

# cc-test: the pack of the carried layout, the amalgamation, the test files
# and the libraries testfixture links (sqlite/build.sh, whose
# OUT/sqlite-suite/drive is the drive of the SQLite suite), then the program
# itself, held as clang is, but for the two functions of the development
# probe it links (--dev, the one in the tree).
py nonos_llvm sqlite "$CACHE" "$OUT/sqlite" > /dev/null
NONOS_MUSL="$MUSL" NONOS_SRC_CACHE="$CACHE" bash "$HERE/sqlite/build.sh" "$OUT/sqlite-suite" nonos
py nonos_llvm.pack "$PACK" --carried "$TC/llvm" --sources "$OUT/sqlite" --test "$HERE/test" \
	--sqlite "$OUT/sqlite-suite"
OBJS=()
while IFS= read -r o; do OBJS+=("$o"); done < <(ninja -C "$B" -t query bin/cc-test \
	| awk '/^    [^| ]/ && $1 ~ /\/cc-test\.dir\/.*\.o$/ {print $1}')
[ ${#OBJS[@]} -gt 0 ] || fail "no object of cc-test in $B/build.ninja"
for o in "${OBJS[@]}"; do mkdir -p "$B/$(dirname "$o")" && step "$o"; done
step bin/cc-test
bash "$CHECK" program x86_64 "$B/bin/cc-test" "$MUSL" --dev > "$OUT/cc-test.native" || fail "cc-test is not native"
mkdir -p "$OUT/bin"
llvm-strip -o "$OUT/bin/cc-test" "$B/bin/cc-test"
rc=0
py nonos_llvm size "$ROOT" clang="$TC/llvm/bin/clang" ld.lld="$TC/llvm/bin/ld.lld" \
	cc-test="$OUT/bin/cc-test" > "$OUT/sizes.txt" || rc=$?
[ "$rc" = 0 ] || [ "$rc" = 3 ] || fail "sizes not measured"
cat "$OUT/sizes.txt" "$TC/clang.native" "$TC/lld.native" "$OUT/cc-test.native"
[ "$rc" = 0 ] || echo "nonos_llvm: over the image bound: no call loads these (adr/0006)"
