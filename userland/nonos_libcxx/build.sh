#!/usr/bin/env bash
# Build LLVM C++ runtime for NONOS: libc++, libc++abi and libunwind, as
# static archives on the NONOS C library (userland/nonos_musl), and
# nonos-c++, the driver that compiles and links C++ the way nonos-cc does C.
#
#   userland/nonos_libcxx/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_libcxx) or aarch64
# (target/nonos_libcxx-aarch64).
#
# It needs userland/nonos_musl/build.sh to have run for the same arch
# (target/nonos_musl, or target/nonos_musl-<arch> past x86_64), or NONOS_SYSROOT
# naming its sysroot. LLVM_DL names a directory already holding the pinned
# tarballs instead of fetching them; JOBS bounds the parallel compiles.
# Output: $OUT/sysroot, the C library sysroot with the C++ headers and
# archives added, and $OUT/nonos-c++.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX=""; MARCH="-march=x86-64" ;;
	aarch64) SUFFIX="-aarch64"; MARCH="-march=armv8-a -mbranch-protection=standard" ;;
	*) echo "build.sh: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_libcxx$SUFFIX}"
MUSL_DIR="nonos_musl$SUFFIX"
TRIPLE="$ARCH-unknown-linux-musl"
MUSL_SYSROOT="${NONOS_SYSROOT:-$ROOT/target/$MUSL_DIR/sysroot}"
[ -f "$MUSL_SYSROOT/lib/libc.a" ] || { echo "build.sh: no $MUSL_SYSROOT; run userland/nonos_musl/build.sh first" >&2; exit 1; }
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
rm -f "$OUT/nonos-c++"
MUSL_SYSROOT="$(cd "$MUSL_SYSROOT" && pwd)"

# LLVM 21.1.8, the release tools/nix/pins.nix llvmPackages_21 is at, as
# the project tarball the release publishes (libc++ reads LLVM libc shared
# headers, which no per-project tarball of this release carries). Only the
# trees a runtimes build reads are unpacked.
V=21.1.8
TAR_SUM=4633a23617fa31a3ea51242586ea7fb1da7140e426bd62fc164261fe036aa142
DL="${LLVM_DL:-$OUT/dl}"
TAR="$DL/llvm-project-$V.src.tar.xz"
mkdir -p "$DL"
[ -f "$TAR" ] || {
	curl -fsSL --retry 5 --retry-delay 10 -o "$TAR.part" "https://github.com/llvm/llvm-project/releases/download/llvmorg-$V/llvm-project-$V.src.tar.xz"
	mv "$TAR.part" "$TAR"
}
echo "$TAR_SUM  $TAR" | sha256sum -c --quiet -
SRC="$OUT/src"
rm -rf "$SRC"
mkdir -p "$SRC"
tar -xJf "$TAR" -C "$SRC" --strip-components=1 \
	"llvm-project-$V.src/cmake" "llvm-project-$V.src/runtimes" "llvm-project-$V.src/libcxx" \
	"llvm-project-$V.src/libcxxabi" "llvm-project-$V.src/libunwind" "llvm-project-$V.src/libc" \
	"llvm-project-$V.src/third-party" "llvm-project-$V.src/llvm/cmake" "llvm-project-$V.src/llvm/utils"

# The C++ runtime goes into a copy of the sysroot of the C library, so one
# sysroot holds every header and archive a C++ program links.
SYSROOT="$OUT/sysroot"
rm -rf "$SYSROOT"
cp -R "$MUSL_SYSROOT" "$SYSROOT"
RESOURCE="$(clang -print-resource-dir)/include"
FLAGS="--target=$TRIPLE --sysroot=$SYSROOT -nostdinc -isystem $SYSROOT/include -isystem $RESOURCE -fPIC $MARCH -fstack-protector-strong -fstack-clash-protection"
# Retain a stable path in assertions and diagnostics from the LLVM sources.
FLAGS+=" -ffile-prefix-map=$SRC=/usr/src/llvm"

# Static archives only: NONOS has no dynamic loader. libc++abi unwinds with
# The libunwind of LLVM, which finds each image unwind tables through
# dl_iterate_phdr over the program headers the crt1 of the C library hands it.
# No compiler-rt is asked for: nonos-c++ links the builtins nonos-cc does.
# A STATIC_LIBRARY try-compile links nothing, so every library check passes:
# the C library has no __cxa_thread_atexit_impl, so libc++abi keeps its own
# list of thread_local destructors (cxa_thread_atexit.cpp).
B="$OUT/build"
rm -rf "$B"
cmake -G Ninja -S "$SRC/runtimes" -B "$B" \
	-DLLVM_ENABLE_RUNTIMES="libcxx;libcxxabi;libunwind" \
	-DCMAKE_BUILD_TYPE=Release \
	-DCMAKE_INSTALL_PREFIX="$SYSROOT" \
	-DCMAKE_SYSTEM_NAME=Linux \
	-DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ -DCMAKE_ASM_COMPILER=clang \
	-DCMAKE_C_COMPILER_TARGET="$TRIPLE" -DCMAKE_CXX_COMPILER_TARGET="$TRIPLE" \
	-DCMAKE_ASM_COMPILER_TARGET="$TRIPLE" \
	-DCMAKE_AR="$(command -v llvm-ar)" -DCMAKE_RANLIB="$(command -v llvm-ranlib)" \
	-DCMAKE_C_FLAGS="$FLAGS" -DCMAKE_CXX_FLAGS="$FLAGS" -DCMAKE_ASM_FLAGS="$FLAGS" \
	-DCMAKE_TRY_COMPILE_TARGET_TYPE=STATIC_LIBRARY \
	-DLIBCXX_HAS_MUSL_LIBC=ON \
	-DLIBCXX_ENABLE_SHARED=OFF -DLIBCXXABI_ENABLE_SHARED=OFF -DLIBUNWIND_ENABLE_SHARED=OFF \
	-DLIBCXXABI_USE_LLVM_UNWINDER=ON -DLIBCXXABI_ENABLE_STATIC_UNWINDER=ON \
	-DLIBCXX_USE_COMPILER_RT=OFF -DLIBCXXABI_USE_COMPILER_RT=OFF -DLIBUNWIND_USE_COMPILER_RT=OFF \
	-DLIBCXX_INCLUDE_TESTS=OFF -DLIBCXX_INCLUDE_BENCHMARKS=OFF \
	-DLIBCXXABI_INCLUDE_TESTS=OFF -DLIBUNWIND_INCLUDE_TESTS=OFF \
	-DLIBCXXABI_HAS_CXA_THREAD_ATEXIT_IMPL=OFF \
	> "$OUT/configure.log" 2>&1 || { tail -40 "$OUT/configure.log"; exit 1; }
ninja -C "$B" ${JOBS:+-j"$JOBS"} install-cxx install-cxxabi install-unwind > "$OUT/build.log" 2>&1 \
	|| { tail -40 "$OUT/build.log"; exit 1; }
# The runtime reaches the kernel only through the C library: an archive
# holding a trap of its own stops the build, and takes the four archives with
# it. The driver of an earlier run is already gone: native or not built.
ARCHIVES=("$SYSROOT/lib/libc++.a" "$SYSROOT/lib/libc++abi.a" "$SYSROOT/lib/libc++experimental.a" "$SYSROOT/lib/libunwind.a")
bash "$ROOT/tools/nonos-native-check" objects "$ARCH" "${ARCHIVES[@]}" || { rm -f "${ARCHIVES[@]}"; exit 1; }
# A strong reference the C library cannot meet stops the build here, not at
# the link of the first program that uses thread_local.
if llvm-nm -A "$SYSROOT/lib/libc++abi.a" | grep -E ' U __cxa_thread_atexit_impl$'; then
	echo "build.sh: libc++abi.a needs __cxa_thread_atexit_impl, which the C library lacks" >&2
	rm -f "${ARCHIVES[@]}"; exit 1
fi

sed -e "s|@SYSROOT@|$SYSROOT|g" -e "s|@TRIPLE@|$TRIPLE|g" -e "s|@MARCH@|$MARCH|g" \
	-e "1s|.*|#!$(command -v bash)|" "$HERE/nonos-c++.in" > "$OUT/nonos-c++"
chmod +x "$OUT/nonos-c++"
echo "nonos_libcxx: $SYSROOT/lib/libc++.a ($ARCH)"
