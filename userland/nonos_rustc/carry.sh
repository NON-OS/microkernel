#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The toolchain as rustc-test carries it, a sysroot (rustc itself is the
# program that carries it, drive/compile.rs):
#
#   bin/cargo                                   stripped
#   lib/rustlib/x86_64-unknown-linux-musl/lib   std of the triple rustc runs
#                                               as (build scripts), and under
#                                               self-contained/ the start
#                                               files and libc.a of the NONOS
#                                               C library (musl-root)
#   lib/rustlib/x86_64-unknown-linux-musl/bin/rust-lld   stripped
#   lib/rustlib/x86_64-nonos-user/lib           std of toolchain/nonos-std and
#                                               nonos_rt.o, the start object
#   lib/rustlib/x86_64-nonos-user/target.json   the spec, where rustc finds it
#
#   userland/nonos_rustc/carry.sh BUILD NONOS_MUSL OUT NATIVE
# BUILD is the build directory of the bootstrap (its dist/ tarballs). cargo
# and rust-lld are held to nonos-native-check, whose lines go to NATIVE.
set -euo pipefail
[ $# -eq 4 ] || { echo "usage: carry.sh BUILD NONOS_MUSL OUT NATIVE" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
B="$1" MUSL="$2" OUT="$3" NATIVE="$4"
HOST=x86_64-unknown-linux-musl TARGET=x86_64-nonos-user
py() { (cd "$ROOT/tools" && python3 -m "$@"); }
ALL="$OUT.all"
rm -rf "$OUT" "$ALL"
py nonos_rustc merge "$ALL" "$B"/dist/rustc-nightly-$HOST.tar.* "$B"/dist/cargo-nightly-$HOST.tar.* \
	"$B"/dist/rust-std-nightly-$HOST.tar.* "$B"/dist/rust-std-nightly-$TARGET.tar.* > /dev/null
lld="lib/rustlib/$HOST/bin/rust-lld"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$ALL/bin/cargo" "$MUSL" > "$NATIVE"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$ALL/$lld" "$MUSL" >> "$NATIVE"
mkdir -p "$OUT/bin" "$OUT/lib/rustlib/$HOST/bin" "$OUT/lib/rustlib/$TARGET"
llvm-strip -o "$OUT/bin/cargo" "$ALL/bin/cargo"
llvm-strip -o "$OUT/$lld" "$ALL/$lld"
cp -R "$ALL/lib/rustlib/$HOST/lib" "$OUT/lib/rustlib/$HOST/lib"
cp -R "$ALL/lib/rustlib/$TARGET/lib" "$OUT/lib/rustlib/$TARGET/lib"
cp "$ROOT/userland/$TARGET.json" "$OUT/lib/rustlib/$TARGET/target.json"
# The start object every program of the NONOS user target links, built as
# toolchain/nonos-pack.sh builds it.
cargo rustc -q --manifest-path "$ROOT/toolchain/nonos-rt/Cargo.toml" --release --target "$ROOT/userland/$TARGET.json" \
	--target-dir "$OUT.rt" -Zbuild-std=core -- --emit "obj=$OUT/lib/rustlib/$TARGET/lib/nonos_rt.o"
rm -rf "$ALL" "$OUT.rt"
echo "carry.sh: $OUT, $(find "$OUT" -type f | wc -l) files"
