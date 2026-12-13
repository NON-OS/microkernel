#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# dart-hello on Linux: the objects build.sh linked for NONOS (main.o, the
# snapshot hello.o and the archive of the engine) linked again with the
# stock musl of the pinned tarball (userland/nonos_lua/test/host-musl.sh)
# and the C++ runtime of nonos_libcxx, run, its output held to
# hello.expected byte for byte and its exit code to 0. The runtime takes
# the linked snapshot only when the two are of one release and one set of
# features, so this run is the proof that they agree as well.
#   bash userland/nonos_dart/test/hello.sh [out-dir]
# NONOS_LIBCXX names the C++ runtime build (default target/nonos_libcxx),
# NONOS_DART_HOST where the stock musl is built (default target/nonos_dart-host).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_dart}" && pwd)"
LIB="$(cd "${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx}" && pwd)/sysroot/lib"
ENGINE="$OUT/gn/obj/runtime/engine/libdart_engine_aot_static.a"
for f in "$OUT/hello/main.o" "$OUT/hello/hello.o" "$ENGINE"; do
	[ -f "$f" ] || { echo "nonos_dart hello: no $f; run build.sh first" >&2; exit 1; }
done
# compiler-rt builtins (the 128-bit division of BoringSSL), found as nonos-cc finds them.
RT="${NONOS_RT:-$(clang --target=x86_64-unknown-linux-musl -print-libgcc-file-name)}"
[ -f "$RT" ] || { echo "nonos_dart hello: no compiler-rt builtins at $RT; NONOS_RT names them" >&2; exit 1; }
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_DART_HOST:-$ROOT/target/nonos_dart-host}/musl")"
bash "$HCC" -Wl,--eh-frame-hdr -o "$OUT/hello/dart-hello-linux" "$OUT/hello/main.o" "$OUT/hello/hello.o" \
	"$ENGINE" "$LIB/libc++.a" "$LIB/libc++abi.a" "$LIB/libunwind.a" "$RT"
code=0
"$OUT/hello/dart-hello-linux" > "$OUT/hello/linux.out" 2> "$OUT/hello/linux.err" || code=$?
[ "$code" = 0 ] || { cat "$OUT/hello/linux.err" >&2; echo "nonos_dart hello: exit code $code" >&2; exit 1; }
diff -u "$HERE/../hello.expected" "$OUT/hello/linux.out" >&2 ||
	{ echo "nonos_dart hello: the output differs from hello.expected" >&2; exit 1; }
echo "nonos_dart hello: the Linux output is hello.expected"
