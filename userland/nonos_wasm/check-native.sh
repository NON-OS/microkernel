#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# wasm for NONOS, checked on the build machine without running it, so for
# x86_64 and aarch64 alike (test.sh and spec/run.sh run the host build):
#   userland/nonos_wasm/check-native.sh [nonos_wasm-out [arch]]
# arch is x86_64 (the default, target/nonos_wasm) or aarch64
# (target/nonos_wasm-aarch64); build.sh comes first. wasm.full, the program
# with its symbols, is a static PIE for that machine with no loader and only
# relative relocations, whose every trap into the kernel is in a function of
# the NONOS C library; bin/wasm is that program stripped and nothing else;
# and a C file that traps by itself is refused. Running wasm needs a booted
# image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_wasm check: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_wasm$SUFFIX}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_wasm check: $*" >&2; exit 1; }

bash "$CHECK" program "$ARCH" "$OUT/wasm.full" "$MUSL" --pins "$WORK/pins" > "$WORK/wasm.log" || fail "wasm is not native"
llvm-strip -o "$WORK/wasm" "$OUT/wasm.full"
cmp -s "$WORK/wasm" "$OUT/bin/wasm" || fail "$OUT/bin/wasm is not $OUT/wasm.full stripped"
# Its pin table (adr/0008) added to the copy, as a build would add it.
bash "$CHECK" pins "$ARCH" "$WORK/wasm" "$WORK/pins" > /dev/null || fail "the pin table of wasm is refused"

bash "$CHECK" refuses "$ARCH" "$MUSL" > "$WORK/refuses.log" || fail "a trapping file was not refused"
echo "nonos_wasm check $ARCH: $(sed 's/^[^:]*: [^:]*: //' "$WORK/wasm.log"); trap fixture refused"
