#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The toolchain as rustc-test carries it, a sysroot (rustc itself is the
# program that carries it, drive/compile.rs):
#
#   lib/rustlib/x86_64-unknown-linux-musl/lib   std of the triple rustc runs
#                                               as (build scripts), and under
#                                               self-contained/ the start
#                                               files and libc.a of the NONOS
#                                               C library (musl-root), its
#                                               crt1.o as rcrt1.o
#   lib/rustlib/x86_64-nonos-user/lib           std of toolchain/nonos-std and
#                                               nonos_rt.o, the start object
#   lib/rustlib/x86_64-nonos-user/target.json   the spec, where rustc finds it
#
#   userland/nonos_rustc/carry.sh BUILD NONOS_MUSL OUT NATIVE LLD
# BUILD is the build directory of the bootstrap (its dist/ tarballs).
# rust-lld is held to nonos-native-check, whose lines go to NATIVE, and
# written stripped to LLD. Neither it nor cargo is carried: each runs in
# rustc-test as a library, which answers a link by its name (link.rs).
set -euo pipefail
[ $# -eq 5 ] || { echo "usage: carry.sh BUILD NONOS_MUSL OUT NATIVE LLD" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
B="$1" MUSL="$2" OUT="$3" NATIVE="$4" LLD="$5"
HOST=x86_64-unknown-linux-musl TARGET=x86_64-nonos-user
py() { (cd "$ROOT/tools" && python3 -m "$@"); }
ALL="$OUT.all"
rm -rf "$OUT" "$ALL"
py nonos_rustc merge "$ALL" "$B"/dist/rustc-nightly-$HOST.tar.* \
	"$B"/dist/rust-std-nightly-$HOST.tar.* "$B"/dist/rust-std-nightly-$TARGET.tar.* > /dev/null
lld="lib/rustlib/$HOST/bin/rust-lld"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$ALL/$lld" "$MUSL" > "$NATIVE"
mkdir -p "$OUT/lib/rustlib/$HOST" "$OUT/lib/rustlib/$TARGET" "$(dirname "$LLD")"
llvm-strip -o "$LLD" "$ALL/$lld"
cp -R "$ALL/lib/rustlib/$HOST/lib" "$OUT/lib/rustlib/$HOST/lib"
# rustc links a build script with rcrt1.o, and the one the C library builds
# cannot start a NONOS program (tools/nonos_rustc/startfile.py).
py nonos_rustc start "$OUT/lib/rustlib/$HOST/lib/self-contained" "$MUSL/sysroot/lib" > /dev/null
cp -R "$ALL/lib/rustlib/$TARGET/lib" "$OUT/lib/rustlib/$TARGET/lib"
cp "$ROOT/userland/$TARGET.json" "$OUT/lib/rustlib/$TARGET/target.json"
# The start object every program of the NONOS user target links, the code
# toolchain/nonos-pack.sh builds, by the compiler of this build against the
# core it built for the target: a build of core would resolve the crates of
# the library workspace, and the build has no network. The target is named,
# found in the sysroot, as x.py named it and rustc on NONOS names it: core
# built for a named target is refused by a target given as a path (E0461).
cp "$ROOT/userland/$TARGET.json" "$ALL/lib/rustlib/$TARGET/target.json"
"$B/x86_64-unknown-linux-gnu/stage1/bin/rustc" -Zunstable-options --edition 2021 --crate-type lib \
	--crate-name nonos_rt -Copt-level=3 -Ccodegen-units=1 --sysroot "$ALL" --target "$TARGET" \
	"$ROOT/toolchain/nonos-rt/src/lib.rs" --emit "obj=$OUT/lib/rustlib/$TARGET/lib/nonos_rt.o"
rm -rf "$ALL"
echo "carry.sh: $OUT, $(find "$OUT" -type f | wc -l) files"
