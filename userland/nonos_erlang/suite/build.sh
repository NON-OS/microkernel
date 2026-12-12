#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# erlang-test, the NONOS BEAM emulator with kernel, stdlib, compiler,
# chosen test suites and the runner carried inside (README.md), from the
# build userland/nonos_erlang/build.sh made in OUT:
#   bash userland/nonos_erlang/suite/build.sh [out-dir [arch]]
# The beam files come from the Erlang of ../host.sh (HOST, default
# target/erlang-host), which stage.sh compiles the suites with; the pack of
# the stage (tools/nonos_erlang/pack.py) is written to
# OUT/test-suite/erlang-test.pack; the program is linked in the emulator
# tree with the compiler and libraries of beam (erlang-test.mk), and kept
# only as a static PIE with no loader named, relative relocations alone
# and every trap a function of the NONOS C library (tools/nonos-native-
# check). Output: OUT/test-suite/erlang-test, what that check printed
# beside it, and OUT/bin/erlang-test, stripped.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_erlang suite: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_erlang$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
fail() { echo "nonos_erlang suite: $*" >&2; exit 1; }
[ "$(cat "$OUT/build/.nonos-arch" 2>/dev/null)" = "$ARCH" ] ||
	fail "$OUT is not an emulator build for $ARCH: run userland/nonos_erlang/build.sh first"
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "${HOST:-$ROOT/target/erlang-host}")"

T="$OUT/test-suite"
mkdir -p "$T" "$OUT/bin"
rm -f "$T/erlang-test" "$T"/*.o
bash "$HERE/stage.sh" "$HB" "$T" > /dev/null
(cd "$ROOT/tools" && python3 -m nonos_erlang.pack "$T/erlang-test.pack" --stage "$T/stage")
TARGET="$ARCH-unknown-linux-musl"
make -C "$OUT/build/erts/emulator" -f "$TARGET/Makefile" -f "$HERE/erlang-test.mk" TYPE=opt FLAVOR=emu \
	TARGET="$TARGET" ERL_TOP="$OUT/build" ERLANG_TEST_DIR="$T" "$T/erlang-test" > "$T/make.log" 2>&1 ||
	{ tail -n 30 "$T/make.log" >&2; fail "erlang-test did not link"; }
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$T/erlang-test" "$MUSL" > "$T/native" ||
	fail "erlang-test is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/erlang-test" "$T/erlang-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$OUT/bin/erlang-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "erlang-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_erlang suite: $OUT/bin/erlang-test for $ARCH, $size bytes, $(wc -c < "$T/erlang-test.pack") of them carried files; $(cat "$T/native")"
