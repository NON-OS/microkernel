#!/usr/bin/env bash
# The NONOS C library laid out where Zig links a program against it:
#   userland/nonos_zig/libc-layout.sh DIR SYSROOT [ARCH]
# writes DIR/include, DIR/crt, DIR/gcc and DIR/libc.txt naming them, as copies,
# so DIR is whole on its own. Zig links a static PIE with rcrt1.o; the NONOS
# start file is crt1.o, which nonos-cc links, so rcrt1.o is that file, and
# crt1.o itself, which Zig never links for a PIE, is not carried twice. The
# objects a GCC install would add hold nothing the NONOS link has, so they
# are empty, and for ARCH, x86_64 (the default) or aarch64.
set -euo pipefail
DIR="$1" SYSROOT="$2" ARCH="${3:-x86_64}"
[ -e "$SYSROOT/lib/libc.a" ] || { echo "nonos_zig: no C library in $SYSROOT: build userland/nonos_musl first" >&2; exit 1; }
mkdir -p "$DIR"
DIR="$(cd "$DIR" && pwd)"
rm -rf "$DIR/include" "$DIR/crt" "$DIR/gcc"
mkdir -p "$DIR/crt" "$DIR/gcc"
cp -R "$SYSROOT/include" "$DIR/include"
cp "$SYSROOT"/lib/*.a "$SYSROOT"/lib/crt[in].o "$DIR/crt/"
cp "$SYSROOT/lib/crt1.o" "$DIR/crt/rcrt1.o"
for o in crtbeginS crtendS; do
	clang --target="$ARCH-unknown-linux-musl" -x c -c /dev/null -o "$DIR/gcc/$o.o"
done
printf '%s\n' "include_dir=$DIR/include" "sys_include_dir=$DIR/include" "crt_dir=$DIR/crt" \
	msvc_lib_dir= kernel32_lib_dir= "gcc_dir=$DIR/gcc" darwin_sdk_dir= > "$DIR/libc.txt"
