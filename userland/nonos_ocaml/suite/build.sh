#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# ocaml-test, chosen tests of the testsuite of the OCaml release compiled
# ahead by the cross compiler userland/nonos_ocaml/build.sh made in OUT
# (README.md):
#   bash userland/nonos_ocaml/suite/build.sh [out-dir [arch]]
# tools/nonos_ocaml/wrap.py writes the sources of the cases of cases.txt
# into OUT/test-suite/src and pack.py the pack of the case list and the
# reference outputs, OUT/test-suite/ocaml-test.pack; the cross ocamlopt
# compiles each module with the flags of its test and links them, the
# systhreads library and runner.c into one program (compile.sh), kept
# only as a static PIE with no loader named, relative relocations alone
# and every trap a function of the NONOS C library
# (tools/nonos-native-check). Output:
# OUT/test-suite/ocaml-test, what that check printed beside it, and
# OUT/bin/ocaml-test, stripped. OCAML_TEST_CC links with another C
# compiler (suite/host.sh: the stock musl of the build machine) into
# OUT/test-suite/ocaml-test-linux, with no check.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_ocaml suite: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_ocaml$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
fail() { echo "nonos_ocaml suite: $*" >&2; exit 1; }
X="$OUT/cross"
[ "$(cat "$X/.nonos-arch" 2>/dev/null)" = "$ARCH" ] ||
	fail "$OUT is not an OCaml cross build for $ARCH: run userland/nonos_ocaml/build.sh first"
TREE="$(cd "$ROOT/tools" && python3 -m nonos_ocaml "$ROOT/target/ocaml" --cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
OPT="$X/bin/ocamlopt.opt"
T="$OUT/test-suite"
S="$T/src"
if [ -n "${OCAML_TEST_CC:-}" ]; then
	[ -f "$S/runner.o" ] || fail "no objects in $S: run suite/build.sh first"
	(cd "$S" && "$OPT" -cc "$OCAML_TEST_CC" -o "$T/ocaml-test-linux" -I +unix -I +threads unix.cmxa \
		threads.cmxa ocaml_test.cmx $(cut -d' ' -f1 order | sed 's/\.ml$/.cmx/') runner.o pack.o) \
		> "$T/link-linux.log" 2>&1 || { tail -n 20 "$T/link-linux.log" >&2; fail "ocaml-test-linux did not link"; }
	echo "$T/ocaml-test-linux"
	exit 0
fi
rm -rf "$S" "$T/ocaml-test"
mkdir -p "$S" "$OUT/bin"
(cd "$ROOT/tools" && python3 -m nonos_ocaml.pack "$T/ocaml-test.pack" --tree "$TREE" --suite "$HERE" &&
	python3 -m nonos_ocaml.wrap "$S" --tree "$TREE" --cases "$HERE/cases.txt")
bash "$HERE/compile.sh" "$S" "$OPT" "$MUSL/nonos-cc" "$T/ocaml-test.pack" "$T/ocaml-test"
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$T/ocaml-test" "$MUSL" > "$T/native" ||
	fail "ocaml-test is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$OUT/bin/ocaml-test" "$T/ocaml-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$OUT/bin/ocaml-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "ocaml-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_ocaml suite: $OUT/bin/ocaml-test for $ARCH, $size bytes, $(wc -c < "$T/ocaml-test.pack") of them carried files; $(cat "$T/native")"
