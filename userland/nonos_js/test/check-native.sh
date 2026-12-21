#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# js and the test262 runner for NONOS, checked on the build machine without
# running either, so for x86_64 and aarch64 alike:
#   userland/nonos_js/test/check-native.sh [nonos_js-out [arch]]
# arch is x86_64 (the default, target/nonos_js) or aarch64
# (target/nonos_js-aarch64); build.sh comes first. js.full, the program
# with its symbols, is a static PIE for that machine with no loader and only
# relative relocations, whose every trap into the kernel is in a function of
# the NONOS C library; bin/js is that program stripped and nothing else; the
# test262 runner, built here without the suite, is held to the same; and a
# C file that traps by itself is refused. Running js needs a booted image.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_js test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_js$SUFFIX}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_js test: $*" >&2; exit 1; }

bash "$CHECK" program "$ARCH" "$OUT/js.full" "$MUSL" --pins "$WORK/pins" > "$WORK/js.log" || fail "js is not native"
llvm-strip -o "$WORK/js" "$OUT/js.full"
cmp -s "$WORK/js" "$OUT/bin/js" || fail "$OUT/bin/js is not $OUT/js.full stripped"
# Its pin table (adr/0008) added to the copy, as a build would add it.
bash "$CHECK" pins "$ARCH" "$WORK/js" "$WORK/pins" > /dev/null || fail "the pin table of js is refused"

# The runner, from the files build.sh already fetched and checked where
# they are the same ones; test262 itself is not laid out, the suite of
# QuickJS-ng the runner carries is fetched (QJS_DIR names files at hand).
mkdir -p "$WORK/dl"
for f in quickjs-amalgam.zip cutils.h; do cp "$OUT/dl/$f" "$WORK/dl/" 2>/dev/null || true; done
QJS_DIR="${QJS_DIR:-$WORK/dl}" TEST262_DRIVE=0 CC="$MUSL/nonos-cc" \
	bash "$HERE/../test262/build.sh" "$WORK/t262" "$ARCH" > "$WORK/t262.log" || fail "run-test262 is not native"

bash "$CHECK" refuses "$ARCH" "$MUSL" > "$WORK/refuses.log" || fail "a trapping file was not refused"
detail() { sed 's/^[^:]*: [^:]*: //' "$1"; }
echo "nonos_js test $ARCH: js: $(detail "$WORK/js.log"); run-test262: $(detail "$WORK/t262.log"); trap fixture refused"
