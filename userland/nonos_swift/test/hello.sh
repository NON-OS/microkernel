#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# hello.swift on Linux: the object build.sh compiled for NONOS, linked with
# the stock musl of the pinned tarball (userland/nonos_lua/test/host-musl.sh),
# run, and its output held to hello.expected byte for byte.
#   bash userland/nonos_swift/test/hello.sh [out-dir]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_swift}" && pwd)"
. "$HERE/../swift.sh"
[ -f "$OUT/hello/hello.o" ] || { echo "nonos_swift hello: run build.sh first" >&2; exit 1; }
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_SWIFT_HOST:-$ROOT/target/nonos_swift-host}/musl")"
bash "$HCC" -o "$OUT/hello/swift-hello-linux" "$OUT/hello/hello.o" "$SWIFT_TABLES"
"$OUT/hello/swift-hello-linux" | diff -u "$HERE/../hello.expected" - >&2 ||
	{ echo "nonos_swift hello: the output differs from hello.expected" >&2; exit 1; }
echo "nonos_swift hello: the Linux output is hello.expected"
