#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Dart ahead of time for NONOS (README.md):
#   bash userland/nonos_dart/build.sh [OUT]   (default target/nonos_dart)
# 1. the pinned SDK held to its sha256, the release and the commit of
#    tools/nix/dart-sources.json; 2. runtime.sh: the Dart VM of the sdk tree
#    built by its gn files with the toolchain of the tree: dartaotruntime,
#    held to tools/nonos-native-check, and the archive of the engine;
#    3. hello.dart compiled ahead by the SDK (aot.sh) and linked with main.cc
#    and the archive into dart-hello, one static program, held to the native
#    check, to the 16 MiB the kernel loads, and to one release with the
#    runtime (python3 -m nonos_dart agree).
# NONOS_DART_SRC names the sdk tree (tree.sh writes one; build.sh writes its
# buildtools/ and build/config/gclient_args.gni). The SDK zip is held to its
# sha256 and unpacked to OUT/dart-sdk (python3 -m nonos_dart sdk), fetched
# unless NONOS_DART_SDK_ZIP names it; NONOS_DART_SDK names a dart-sdk
# directory that command wrote (the Nix build fixes its loader first).
# NONOS_MUSL and NONOS_LIBCXX name the built C library and C++ runtime
# (default target/nonos_musl, target/nonos_libcxx).
# Output: OUT/bin/dart-hello, OUT/bin/dartaotruntime, OUT/native.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "${1:-$ROOT/target/nonos_dart}"
OUT="$(cd "${1:-$ROOT/target/nonos_dart}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
LIBCXX="$(cd "${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx}" && pwd)"
SRC="$(cd "${NONOS_DART_SRC:?NONOS_DART_SRC names the sdk tree (tree.sh)}" && pwd)"
fail() { echo "nonos_dart: $*" >&2; exit 1; }
SDK="${NONOS_DART_SDK:-$(cd "$ROOT/tools" && python3 -m nonos_dart sdk "$OUT" --work "$ROOT/target/dart-src" \
	${NONOS_DART_SDK_ZIP:+--from "$NONOS_DART_SDK_ZIP"})}" || fail "no SDK held to the sha256 of the pin"
SDK="$(cd "$SDK" && pwd)"
read -r VERSION COMMIT ZIPSUM < <(python3 -c 'import json, sys
p = json.load(open(sys.argv[1]))
print(p["release"]["version"], p["release"]["commit"], p["sdk_zip"]["sha256"])' "$ROOT/tools/nix/dart-sources.json")
[ "$(cat "$SDK.sha256" 2>/dev/null)" = "$ZIPSUM" ] || fail "$SDK was not unpacked from the zip of the pin"
[ "$(cat "$SDK/version")" = "$VERSION" ] || fail "the SDK is $(cat "$SDK/version"), the pin is $VERSION"
[ "$(cat "$SDK/revision")" = "$COMMIT" ] || fail "the SDK is of the commit $(cat "$SDK/revision"), not $COMMIT"
TREE="$(awk '$1 == "MAJOR" { a = $2 } $1 == "MINOR" { b = $2 } $1 == "PATCH" { c = $2 }
	END { print a "." b "." c }' "$SRC/tools/VERSION")"
[ "$TREE" = "$VERSION" ] || fail "the sdk tree is of $TREE, the pin is $VERSION"
"$SDK/bin/utils/gen_snapshot" --version > "$OUT/gen_snapshot.version" 2>&1
. "$HERE/runtime.sh"
NONOS_MUSL="$MUSL" NONOS_DART_SDK="$SDK" bash "$HERE/aot.sh" "$HERE/hello.dart" "$OUT/hello"
# The defines gn gives the engine (obj/runtime/engine/engine_aot_set.ninja)
# that the headers main.cc reads depend on.
"$LIBCXX/nonos-c++" -c -O2 -std=c++20 -fno-rtti -DNDEBUG -DPRODUCT -DDART_PRECOMPILED_RUNTIME \
	-DTARGET_ARCH_X64 -DDART_TARGET_OS_LINUX -I"$SRC/runtime" -I"$SRC/runtime/engine" \
	-o "$OUT/hello/main.o" "$HERE/main.cc"
"$LIBCXX/nonos-c++" -o "$OUT/hello/dart-hello" "$OUT/hello/main.o" "$OUT/hello/hello.o" "$DART_ENGINE" ||
	fail "dart-hello did not link"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$OUT/hello/dart-hello" "$MUSL" --pins "$OUT/hello/dart-hello.pins" >> "$OUT/native" ||
	fail "dart-hello is refused: it is not a program of the NONOS C library alone"
PYTHONPATH="$ROOT/tools" python3 -m nonos_dart agree "$OUT/gen_snapshot.version" "$DART_ENGINE" "$OUT/hello/hello.S" ||
	fail "gen_snapshot of the SDK and the runtime built here are not of one release"
mkdir -p "$OUT/bin"
llvm-strip -o "$OUT/bin/dart-hello" "$OUT/hello/dart-hello"
llvm-strip -o "$OUT/bin/dartaotruntime" "$GN_OUT/dartaotruntime"
# Each pin table (adr/0008), the last write of each program.
bash "$ROOT/tools/nonos-native-check" pins x86_64 "$OUT/bin/dart-hello" "$OUT/hello/dart-hello.pins" >> "$OUT/native"
bash "$ROOT/tools/nonos-native-check" pins x86_64 "$OUT/bin/dartaotruntime" "$OUT/dartaotruntime.pins" >> "$OUT/native"
[ "$(wc -c < "$OUT/bin/dart-hello")" -le $((16 << 20)) ] || fail "dart-hello is over the 16 MiB the kernel loads"
echo "nonos_dart: Dart $VERSION, dart-hello $(wc -c < "$OUT/bin/dart-hello") bytes," \
	"dartaotruntime $(wc -c < "$OUT/bin/dartaotruntime") bytes"
