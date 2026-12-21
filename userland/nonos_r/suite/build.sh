#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Link r-test: runner.c, embed.c and end.c over the libR.a of an R tree.
#   bash userland/nonos_r/suite/build.sh host HR OUT
#   bash userland/nonos_r/suite/build.sh nonos RB OUT
#   bash userland/nonos_r/suite/build.sh probe RB OUT
# host: the host R tree HR (suite/host.sh), the C compiler of the build
# machine (HOST_CC, default cc) and the link `R CMD config --ldflags` of
# that R gives; the program is OUT, for the Linux reference. nonos: the R
# tree RB that build.sh of userland/nonos_r built for NONOS, linked by
# nonos-cc (NONOS_MUSL) with the archives RB/r-test.link names
# (static-pkgs.sh), the program held to tools/nonos-native-check program
# for NONOS_R_ARCH (default x86_64) and refused over the 16 MiB the kernel
# loads (ELF_MAX in src/syscall/microkernel/capsule_load/bounds.rs). Output: OUT and, for
# nonos, OUT.native, what the check printed. probe: the same objects and
# archives linked by PROBE_CC, the host-cc of
# userland/nonos_lua/test/host-musl.sh, over the stock musl, with the
# builtins NONOS_RT, for the call probe of test/run.sh.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ "$#" -eq 3 ] || { echo "usage: build.sh host|nonos|probe R-TREE OUT" >&2; exit 2; }
KIND="$1"
RT="$(cd "$2" && pwd)"
OUT="$3"
fail() { echo "nonos_r suite: $*" >&2; exit 1; }
SRCS=("$HERE/runner.c" "$HERE/embed.c" "$HERE/end.c")
INC=(-I"$HERE" -I"$ROOT/userland/nonos_perl/suite" -I"$ROOT/userland/nonos_ruby/suite" -I"$RT/include")
FLAGS=(-std=gnu11 -O2 -D_GNU_SOURCE -Wall -Wextra -Werror -Wno-unused-parameter)
# At most this many bytes: the largest program image the kernel loads.
MAX_BYTES=$((16 * 1024 * 1024))
[ -f "$RT/lib/libR.a" ] || fail "no $RT/lib/libR.a"
case "$KIND" in
	host)
		read -r -a link < <(cd "$RT" && bin/R CMD config --ldflags)
		"${HOST_CC:-cc}" "${FLAGS[@]}" "${INC[@]}" -o "$OUT" "${SRCS[@]}" "${link[@]}" ||
			fail "the host r-test did not link"
		echo "nonos_r suite: $OUT for the build machine" ;;
	nonos)
		MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
		[ -f "$RT/r-test.link" ] || fail "no $RT/r-test.link: run userland/nonos_r/build.sh first"
		mapfile -t link < "$RT/r-test.link"
		"$MUSL/nonos-cc" "${FLAGS[@]}" "${INC[@]}" -o "$OUT.full" "${SRCS[@]}" "${link[@]}" ||
			fail "r-test did not link"
		bash "$ROOT/tools/nonos-native-check" program "${NONOS_R_ARCH:-x86_64}" "$OUT.full" "$MUSL" > "$OUT.native" ||
			fail "r-test is refused: it is not a program of the NONOS C library alone"
		llvm-strip -o "$OUT" "$OUT.full"
		size="$(wc -c < "$OUT")"
		[ "$size" -le "$MAX_BYTES" ] || fail "r-test is $size bytes, over the 16 MiB the kernel loads"
		echo "nonos_r suite: $OUT for ${NONOS_R_ARCH:-x86_64}, $size bytes; $(cat "$OUT.native")" ;;
	probe)
		[ -x "${PROBE_CC:-}" ] && [ -f "${NONOS_RT:-}" ] || fail "probe needs PROBE_CC and NONOS_RT"
		# libm is in the libc.a of musl; -lm would find the one of the build machine.
		mapfile -t link < <(grep -vx -- -lm "$RT/r-test.link")
		"$PROBE_CC" "${FLAGS[@]}" "${INC[@]}" -o "$OUT" "${SRCS[@]}" "${link[@]}" "$NONOS_RT" ||
			fail "r-test over the stock musl did not link"
		echo "nonos_r suite: $OUT over the stock musl, for the call probe" ;;
	*) fail "build for host, nonos or probe, not $KIND" ;;
esac
