#!/usr/bin/env bash
# The compiler-rt builtins archive NONOS links into every C program
# (NONOS_RT, userland/nonos_musl/nonos-cc.in:28), made the same way on every
# build host: tools/nix/capsules.nix (linuxBuiltins) runs this, and
# tools/nonos_builtins/test_half.py runs it to probe what it made.
#   build.sh BUILTINS ARCH ARCHIVE
# BUILTINS is compiler-rt/lib/builtins of the pinned LLVM; ARCH x86_64
# (GENERIC_SOURCES and x86_80_BIT_SOURCES, as its CMakeLists names them) or
# aarch64 (GENERIC_SOURCES). Objects are made in the current directory.
#
# Half floats: the CMakeLists of compiler-rt compiles every builtin with
# -DCOMPILER_RT_HAS_FLOAT16 once the compiler takes _Float16 for the
# target, and fp_extend.h and fp_trunc.h then type the half float of
# __extendhfsf2, __truncsfhf2 and the rest as _Float16, passed where the
# psABI puts it (%xmm0 on x86_64, h0 on aarch64). Without it they take a
# uint16_t in %edi or w0, which no caller compiled by clang passes. The
# define is given here as CMake gives it, and a compiler without _Float16
# for the target is refused rather than given the other ABI.
set -euo pipefail
b="$1"
arch="$2"
out="$3"
case "$arch" in
x86_64) lists='GENERIC_SOURCES|x86_80_BIT_SOURCES' ;;
aarch64) lists='GENERIC_SOURCES' ;;
*) echo "builtins: no source list for $arch" >&2; exit 1 ;;
esac
target="$arch-unknown-linux-musl"
# The headers of clang alone, as in the Nix sandbox: a musl triple searches
# /usr/include first, and no header of the build machine belongs here.
inc="$(clang -print-resource-dir)/include"
printf '_Float16 f(_Float16 x) { return x; }\n' > float16.c
clang --target="$target" -ffreestanding -c float16.c -o float16.o \
	|| { echo "builtins: clang takes no _Float16 for $target" >&2; exit 1; }
rm -f float16.c float16.o
awk -v lists="^set[(]($lists)\$" '$0 ~ lists { on = 1; next }
     on && /^\)/ { on = 0 }
     on { print $1 }' "$b/CMakeLists.txt" | sort -u > sources
[ "$(wc -l < sources)" -gt 100 ] || { echo "builtins: no source list in $b/CMakeLists.txt" >&2; exit 1; }
while read -r f; do
	clang --target="$target" -nostdinc -isystem "$inc" -ffreestanding -fno-builtin -fomit-frame-pointer \
		-fvisibility=hidden -DVISIBILITY_HIDDEN -fno-stack-protector -O2 \
		-DCOMPILER_RT_HAS_FLOAT16 \
		-c "$b/$f" -o "$(echo "$f" | sed 's|/|_|g; s|\.c$|.o|')"
done < sources
mkdir -p "$(dirname "$out")"
llvm-ar rcsD "$out" $(sed 's|/|_|g; s|\.c$|.o|' sources)
