#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# ruby-test, the NONOS ruby with its tests carried inside (README.md), from
# a CRuby build that userland/nonos_ruby/build.sh made in OUT:
#   bash userland/nonos_ruby/suite/build.sh [out-dir [arch]]
# The pack of the carried files (tools/nonos_ruby/pack.py) is written to
# OUT/test/ruby-test.pack; the program is linked in the build tree with its
# compiler, nonos-ruby-cc, which refuses any object that traps by itself
# (ruby-test.mk). Output: OUT/test/ruby-test, its link line and linker map
# beside it, and OUT/bin/ruby-test, stripped.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" MACHINE=X86-64 ;;
	aarch64) SUFFIX="-aarch64" MACHINE=AArch64 ;;
	*) echo "nonos_ruby suite: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_ruby$SUFFIX}" && pwd)"
fail() { echo "nonos_ruby suite: $*" >&2; exit 1; }
grep -q -- "--host=$ARCH-unknown-linux-musl" "$OUT/build/config.log" ||
	fail "$OUT is not a CRuby build for $ARCH: run userland/nonos_ruby/build.sh first"
[ -x "$OUT/nonos-ruby-cc" ] || fail "no $OUT/nonos-ruby-cc"

# The library make install laid out: one versioned directory, which holds
# the directory of the machine.
LIBS=("$OUT"/install/usr/lib/ruby/[0-9]*.[0-9]*.[0-9]*)
[ ${#LIBS[@]} = 1 ] && [ -d "${LIBS[0]}" ] || fail "not one library directory under $OUT/install/usr/lib/ruby"

T="$OUT/test"
mkdir -p "$T" "$OUT/bin"
(cd "$ROOT/tools" && python3 -m nonos_ruby.pack "$T/ruby-test.pack" \
	--src "$OUT/src" --suite "$HERE" --lib "${LIBS[0]}")
rm -f "$T/ruby-test" "$T"/*.o
# The extensions and encodings are linked in as they are in `ruby`: the top
# makefiles leave EXTOBJS, EXTLIBS and EXTLDFLAGS empty, ext/extmk.rb writes
# them into exts.mk, and common.mk hands the link the encodings as
# EXTENCS=$(ENCOBJS). They are read from exts.mk and handed on the same way.
ext() { make -s --no-print-directory -C "$OUT/build" -f exts.mk --eval "nonos-ext: ; @echo \$($1)" nonos-ext; }
EXTOBJS="$(ext EXTOBJS)"
case " $EXTOBJS " in *" ext/extinit.o "*) ;; *) fail "exts.mk of $OUT names no ext/extinit.o" ;; esac
make -C "$OUT/build" -f GNUmakefile -f "$HERE/ruby-test.mk" RUBY_TEST_DIR="$T" \
	EXTOBJS="$EXTOBJS \$(ENCOBJS)" EXTLIBS="$(ext EXTLIBS)" EXTLDFLAGS="$(ext EXTLDFLAGS)" "$T/ruby-test"

readelf -h "$T/ruby-test" | grep -q 'DYN (Position-Independent' || fail "ruby-test is not a PIE"
readelf -h "$T/ruby-test" | grep -q "Machine:.*$MACHINE" || fail "ruby-test is built for another machine"
! readelf -l "$T/ruby-test" | grep -q INTERP || fail "ruby-test names a dynamic loader"
[ -s "$T/ruby-test.map" ] || fail "no linker map beside ruby-test: it was not linked by nonos-ruby-cc"
llvm-strip -o "$OUT/bin/ruby-test" "$T/ruby-test"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$OUT/bin/ruby-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "ruby-test is $size bytes, over the 16 MiB the kernel loads"
echo "nonos_ruby suite: $OUT/bin/ruby-test for $ARCH, $size bytes, $(wc -c < "$T/ruby-test.pack") of them carried files"
