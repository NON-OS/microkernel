#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# elixir-test, the NONOS BEAM emulator with kernel, stdlib, compiler, the
# applications of Elixir, its test files and the runner carried inside
# (README.md), linked in the emulator build userland/nonos_erlang/build.sh
# made in OUT/erlang:
#   bash userland/nonos_elixir/suite/build.sh [out-dir [arch]]
# out-dir defaults to target/upstream-elixir-test (with -aarch64 for
# aarch64). ../build.sh compiles Elixir into OUT/elixir with the Erlang of
# userland/nonos_erlang/host.sh (HOST, default target/erlang-host); the
# pack of the stage (stage.sh, tools/nonos_elixir/pack.py) is written to
# OUT/test-suite/elixir-test.pack; the program is linked in the emulator
# tree with the compiler and libraries of beam (elixir-test.mk), and kept
# only as a static PIE with no loader named, relative relocations alone and
# every trap a function of the NONOS C library (tools/nonos-native-check).
# Output: OUT/test-suite/elixir-test, what that check printed beside it,
# and OUT/bin/elixir-test, stripped, under the 16 MiB the kernel loads.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_elixir suite: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/upstream-elixir-test$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
fail() { echo "nonos_elixir suite: $*" >&2; exit 1; }
B="$OUT/erlang/build"
[ "$(cat "$B/.nonos-arch" 2>/dev/null)" = "$ARCH" ] ||
	fail "$OUT/erlang is not an emulator build for $ARCH: run userland/nonos_erlang/build.sh $OUT/erlang first"
HOST="${HOST:-$ROOT/target/erlang-host}"
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "$HOST")"
E="$(HOST="$HOST" bash "$ROOT/userland/nonos_elixir/build.sh" "$OUT")"

T="$OUT/test-suite"
mkdir -p "$T" "$OUT/bin"
rm -f "$T/elixir-test" "$T"/*.o
bash "$HERE/stage.sh" "$HB" "$E" "$T" > /dev/null
(cd "$ROOT/tools" && python3 -m nonos_elixir.pack "$T/elixir-test.pack" --stage "$T/stage")
TARGET="$ARCH-unknown-linux-musl"
make -C "$B/erts/emulator" -f "$TARGET/Makefile" -f "$HERE/elixir-test.mk" TYPE=opt FLAVOR=emu \
	TARGET="$TARGET" ERL_TOP="$B" ELIXIR_TEST_DIR="$T" "$T/elixir-test" > "$T/make.log" 2>&1 ||
	{ tail -n 30 "$T/make.log" >&2; fail "elixir-test did not link"; }
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$T/elixir-test" "$MUSL" > "$T/native" ||
	fail "elixir-test is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/elixir-test" "$T/elixir-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$OUT/bin/elixir-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "elixir-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_elixir suite: $OUT/bin/elixir-test for $ARCH, $size bytes, $(wc -c < "$T/elixir-test.pack") of them carried files; $(cat "$T/native")"
