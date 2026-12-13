#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# One Dart program compiled ahead on the build machine, by the pinned SDK:
#   bash userland/nonos_dart/aot.sh PROGRAM.dart DIR
# gen_kernel_aot of the SDK writes the kernel of the program with the
# product platform, gen_snapshot writes its AOT snapshot as assembly
# (--snapshot_kind=app-aot-assembly), and nonos-cc assembles it into
# DIR/NAME.o, which defines _kDartSnapshotData and _kDartSnapshotText for
# main.cc. NONOS_DART_SDK names the dart-sdk directory python3 -m
# nonos_dart sdk unpacked from the pinned zip (build.sh), NONOS_MUSL the
# built C library (default target/nonos_musl).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
[ $# = 2 ] || { echo "usage: aot.sh PROGRAM.dart DIR" >&2; exit 2; }
SDK="${NONOS_DART_SDK:?NONOS_DART_SDK names the dart-sdk directory of the pinned zip}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
ZIPSUM="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["sdk_zip"]["sha256"])' \
	"$ROOT/tools/nix/dart-sources.json")"
[ "$(cat "${SDK%/}.sha256" 2>/dev/null)" = "$ZIPSUM" ] ||
	{ echo "nonos_dart aot: $SDK was not unpacked from the zip of the pin" >&2; exit 1; }
NAME="$(basename "$1" .dart)"
mkdir -p "$2"
"$SDK/bin/dartaotruntime" "$SDK/bin/snapshots/gen_kernel_aot.dart.snapshot" \
	--platform "$SDK/lib/_internal/vm_platform_product.dill" --aot -Ddart.vm.product=true \
	-o "$2/$NAME.dill" "$1" > "$2/$NAME.kernel.log" 2>&1 ||
	{ cat "$2/$NAME.kernel.log" >&2; echo "nonos_dart aot: $1 did not compile" >&2; exit 1; }
"$SDK/bin/utils/gen_snapshot" --snapshot_kind=app-aot-assembly --assembly="$2/$NAME.S" "$2/$NAME.dill" ||
	{ echo "nonos_dart aot: gen_snapshot refused $1" >&2; exit 1; }
"$MUSL/nonos-cc" -c -o "$2/$NAME.o" "$2/$NAME.S"
rm -f "$2/$NAME.dill"
