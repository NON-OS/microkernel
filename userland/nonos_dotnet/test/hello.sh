#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# dotnet-hello on Linux: the parts build.sh linked for NONOS (OUT/hello/parts:
# hello.o of ilc and the prebuilt archives of the NativeAOT pack) linked
# again with the stock musl of the pinned tarball
# (userland/nonos_lua/test/host-musl.sh), run, its output held to
# hello.expected byte for byte and its exit code to 0.
#   bash userland/nonos_dotnet/test/hello.sh [OUT]
# NONOS_DOTNET_HOST names where the stock musl is built (default
# target/nonos_dotnet-host). The program it writes, OUT/hello/dotnet-hello-linux,
# is the one the call probe runs (probe.sh).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_dotnet}" && pwd)"
fail() { echo "nonos_dotnet hello: $*" >&2; exit 1; }
[ -f "$OUT/hello/parts" ] || fail "no $OUT/hello/parts; run build.sh first"
mapfile -t PARTS < "$OUT/hello/parts"
for f in "${PARTS[@]}"; do [ -f "$f" ] || fail "no $f; run build.sh first"; done
# compiler-rt builtins, found as nonos-cc finds them.
RT="${NONOS_RT:-$(clang --target=x86_64-unknown-linux-musl -print-libgcc-file-name)}"
[ -f "$RT" ] || fail "no compiler-rt builtins at $RT; NONOS_RT names them"
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_DOTNET_HOST:-$ROOT/target/nonos_dotnet-host}/musl")"
bash "$HCC" -o "$OUT/hello/dotnet-hello-linux" "${PARTS[@]}" -Wl,--gc-sections -Wl,-z,nostart-stop-gc "$RT"
code=0
"$OUT/hello/dotnet-hello-linux" > "$OUT/hello/linux.out" 2> "$OUT/hello/linux.err" || code=$?
[ "$code" = 0 ] || { cat "$OUT/hello/linux.err" >&2; fail "exit code $code"; }
diff -u "$HERE/../hello.expected" "$OUT/hello/linux.out" >&2 || fail "the output differs from hello.expected"
echo "nonos_dotnet hello: the Linux output is hello.expected"
