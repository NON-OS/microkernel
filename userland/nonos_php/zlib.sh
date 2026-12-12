#!/usr/bin/env bash
# zlib for the zlib extension of PHP, a static library alone:
#   userland/nonos_php/zlib.sh ZLIB_TREE PREFIX CC ARCH
# ZLIB_TREE is the release nonos_java pins (python3 -m nonos_php --zlib),
# copied and built in PREFIX/src with CC (nonos-cc of the NONOS C library,
# or host-cc of the stock musl for host.sh) and installed into PREFIX:
# PREFIX/include and PREFIX/lib/libz.a. Its configure only compiles and
# links the programs it tries, never runs them, so it is the same for a
# cross build.
set -euo pipefail
ZSRC="$1" PREFIX="$2" CC="$3" ARCH="$4"
rm -rf "$PREFIX"
mkdir -p "$PREFIX"
PREFIX="$(cd "$PREFIX" && pwd)"
cp -Rp "$ZSRC" "$PREFIX/src"
cd "$PREFIX/src"
CC="$CC" AR=llvm-ar RANLIB=llvm-ranlib CHOST="$ARCH-unknown-linux-musl" ./configure --static --prefix="$PREFIX"
make -j"${JOBS:-2}" libz.a
make install
