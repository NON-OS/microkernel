#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Embedded Swift for NONOS (README.md):
#   bash userland/nonos_swift/build.sh [OUT]   (default target/nonos_swift)
# 1. swift.sh: the pinned swift-frontend, its embedded standard library and
#    the Swift source, of one release; 2. hello.swift compiled by swiftc.sh
#    and linked by nonos-cc with the Unicode data tables into swift-hello;
#    3. swift-embedded-test (suite/build.sh). Each program is held to
#    tools/nonos-native-check and to the 16 MiB the kernel loads.
# NONOS_MUSL names the built C library (default target/nonos_musl).
# Output: OUT/bin/swift-hello, OUT/bin/swift-embedded-test, OUT/native.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "${1:-$ROOT/target/nonos_swift}"
OUT="$(cd "${1:-$ROOT/target/nonos_swift}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
fail() { echo "nonos_swift: $*" >&2; exit 1; }
. "$HERE/swift.sh"
mkdir -p "$OUT/bin" "$OUT/hello"
bash "$HERE/swiftc.sh" "$OUT/hello/hello.o" "$HERE/hello.swift" -O ||
	fail "hello.swift did not compile"
"$MUSL/nonos-cc" -o "$OUT/hello/swift-hello" "$OUT/hello/hello.o" "$SWIFT_TABLES" ||
	fail "swift-hello did not link"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$OUT/hello/swift-hello" "$MUSL" > "$OUT/native" ||
	fail "swift-hello is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/swift-hello" "$OUT/hello/swift-hello"
NONOS_MUSL="$MUSL" bash "$HERE/suite/build.sh" "$OUT"
cat "$OUT/suite/native" >> "$OUT/native"
echo "nonos_swift: Swift $SWIFT_VERSION, swift-hello $(wc -c < "$OUT/bin/swift-hello") bytes," \
	"swift-embedded-test $(wc -c < "$OUT/bin/swift-embedded-test") bytes"
