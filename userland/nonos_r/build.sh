#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# R 4.6.2 for NONOS and r-test (README.md):
#   bash userland/nonos_r/build.sh [OUT [ARCH]]
# ARCH is x86_64 (the default, OUT target/nonos_r) or aarch64 (OUT
# target/nonos_r-aarch64); the host R and its libraries are of the build machine.
# 1. every pin of tools/nonos_r fetched, held to its sha256 and unpacked
#    (python3 -m nonos_r, NONOS_SRC_CACHE); 2. flang.sh: $NONOS_FLANG and
#    the flang-rt source $NONOS_FLANG_RT_SRC of one version, and flang-rt
#    for NONOS (flang-rt.sh); 3. the six libraries (libs.sh); 4. the host R
#    (suite/host.sh); 5. R configured as a cross build with configure.args
#    (the lines `cross VAR=VALUE` too), nonos-cc, nonos-c++ and the flang;
#    6. dynload.c in place of src/unix/dynload.c and the port of how R
#    starts a program (port.sh, proc.c), the packages with native
#    code as archives (static-pkgs.sh); 7. make of src, the library of the
#    host R, which installed and byte compiled the base packages; 8. R and r-test
#    linked, each held to the native check and to 16 MiB; 9. the pack.
# NONOS_MUSL and NONOS_LIBCXX name the built C library and C++ runtime of
# ARCH (default target/nonos_musl and target/nonos_libcxx, -aarch64 past x86_64).
# Output: OUT/bin/R, OUT/bin/r-test, OUT/share/r-test.pack, OUT/native.
set -euo pipefail

# What autoconf tried last before it stopped: the newest config.log under DIR,
# up to the dump of its variables, which closes it and says nothing of why.
config_log() { # DIR
	local f
	f="$(find "$1" -maxdepth 3 -name config.log -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
	[ -n "$f" ] || return 0
	echo "--- $f" >&2
	sed -n '/^## Cache variables/q;p' "$f" | tail -n 40 >&2
}
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
fail() { echo "nonos_r: $*" >&2; exit 1; }
export NONOS_R_ARCH="${2:-x86_64}"
case "$NONOS_R_ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) fail "no port for $NONOS_R_ARCH (x86_64, aarch64)" ;;
esac
mkdir -p "${1:-$ROOT/target/nonos_r$SUFFIX}"
OUT="$(cd "${1:-$ROOT/target/nonos_r$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
CXXRT="$(cd "${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx$SUFFIX}" && pwd)"
JOBS="${JOBS:-2}"
. "$HERE/flang.sh"
echo "$("$NONOS_FLANG" --version | head -n 1)" > "$OUT/flang-version"
SRC="$(cd "$ROOT/tools" && python3 -m nonos_r "$OUT/r" --cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
python3 -c 'import sys; sys.path.insert(0, sys.argv[1]); from nonos_r import select; select.check(sys.argv[2], open(sys.argv[3]).read())' \
	"$ROOT/tools" "$SRC/R-4.6.2" "$HERE/suite/cases.txt"
NONOS_MUSL="$MUSL" NONOS_LIBCXX="$CXXRT" bash "$HERE/flang-rt.sh" "$OUT/flang-rt"
FRT="$OUT/flang-rt/libflang_rt.runtime.a"
CC="$MUSL/nonos-cc" bash "$HERE/libs.sh" "$SRC" "$OUT/libs" nonos
(cd "$ROOT/tools" && bash "$HERE/suite/host.sh" "$SRC" "$OUT" r)
HR="$OUT/host-r"
RB="$OUT/R-nonos"
bash "$HERE/static-pkgs.sh" shlib "$OUT/shlib"
# The make runs again over a tree it left half made; .nonos-made says it is whole.
if [ ! -f "$RB/.nonos-made" ] && [ ! -f "$RB/Makeconf" ]; then
	rm -rf "$RB"
	cp -a "$SRC/R-4.6.2" "$RB"
	bash "$HERE/port.sh" "$RB"
	mapfile -t args < <(grep -v '^#' "$HERE/configure.args" | grep . | sed 's/^cross //')
	# The base packages need flang-rt (FLIBS) and these libraries only once,
	# in the link of the program: the archives of nonos-shlib take none.
	(cd "$RB" && ./configure --build="$(uname -m)-pc-linux-gnu" --host="$NONOS_R_ARCH-linux-musl" "${args[@]}" \
		CC="$MUSL/nonos-cc" CXX="$CXXRT/nonos-c++" FC="$NONOS_FLANG --target=$NONOS_R_ARCH-unknown-linux-musl" \
		FLIBS="$FRT" AR=llvm-ar RANLIB=llvm-ranlib NM=llvm-nm \
		SHLIB_LD="$OUT/shlib/nonos-shlib" DYLIB_LD="$OUT/shlib/nonos-shlib" \
		CPPFLAGS="-I$OUT/libs/include" LDFLAGS="-L$OUT/libs/lib" \
		CURL_CONFIG="$OUT/libs/bin/curl-config" PCRE2_CONFIG="$OUT/libs/bin/pcre2-config" PKG_CONFIG=false) \
		> "$OUT/configure.log" 2>&1 || { tail -n 30 "$OUT/configure.log" >&2; config_log "$RB"; fail "the cross configure of R failed"; }
	# Without pcre2 R falls back to the PCRE1 it does not build with.
	grep -qx '#define HAVE_PCRE2 1' "$RB/src/include/config.h" || fail "the cross configure of R found no pcre2"
fi
# A changed dynload.c or port file (port.sh) is made again.
for f in proc popen; do cmp -s "$HERE/$f.c" "$RB/src/unix/nonos_$f.c" || rm -f "$RB/.nonos-made"; done
bash "$HERE/port.sh" "$RB"
cmp -s "$HERE/dynload.c" "$RB/src/unix/dynload.c" || { cp "$HERE/dynload.c" "$RB/src/unix/dynload.c"; rm -f "$RB/.nonos-made"; }
if [ ! -f "$RB/.nonos-made" ]; then
	# The make of R runs the R it builds (R_EXE): the host R in its own home
	# stops at makebasedb.R of base. So the C and Fortran of src are made
	# here, src/library left out, and the library is the one the host R of
	# the same tarball and options installed and byte compiled, without the
	# libs of each package, which static-pkgs.sh makes for NONOS.
	# libRblas.so is an archive of nonos-shlib, which a static link does not
	# take by -lRblas: the link of R.bin names it by its path.
	: > "$OUT/make.log"
	for d in scripts include extra appl nmath unix main modules; do
		(cd "$RB/src/$d" && NIX_CC_WRAPPER_SUPPRESS_TARGET_WARNING=1 nice -n 10 make -j"$JOBS" \
			BLAS_LIBS="$RB/lib/libRblas.so" R) >> "$OUT/make.log" 2>&1 ||
			{ tail -n 30 "$OUT/make.log" >&2; fail "the make of src/$d of R for NONOS failed"; }
	done
	rm -rf "$RB/library"
	mkdir -p "$RB/library"
	(cd "$HR/library" && tar -cf - --exclude='./*/libs' .) | (cd "$RB/library" && tar -xf -)
	# The news databases the make of the host R wrote into doc, which news() reads.
	cp "$HR"/doc/NEWS*.rds "$RB/doc/"
	bash "$HERE/static-pkgs.sh" make "$RB" >> "$OUT/make.log" 2>&1 ||
		{ tail -n 30 "$OUT/make.log" >&2; fail "the make of the base packages for NONOS failed"; }
	touch "$RB/.nonos-made"
fi
# The make of share/ is not run here either: its time zones are those the
# make of the host R unpacked, without which R knows no zone.
rm -rf "$RB/share/zoneinfo"
cp -R "$HR/share/zoneinfo" "$RB/share/zoneinfo"
bash "$HERE/static-pkgs.sh" collect "$RB" "$OUT/libs" "$FRT"
mapfile -t objs < <(find "$RB/static" "$RB/lib" -name '*.a' -type f | LC_ALL=C sort)
bash "$ROOT/tools/nonos-native-check" objects "$NONOS_R_ARCH" "${objs[@]}" "$FRT" > "$OUT/native"
mkdir -p "$OUT/bin" "$OUT/share"
mapfile -t link < "$RB/r-test.link"
"$MUSL/nonos-cc" -o "$OUT/bin/R.full" "$RB/src/main/Rmain.o" "${link[@]}" || fail "R did not link"
bash "$ROOT/tools/nonos-native-check" program "$NONOS_R_ARCH" "$OUT/bin/R.full" "$MUSL" >> "$OUT/native"
llvm-strip -o "$OUT/bin/R" "$OUT/bin/R.full"
[ "$(wc -c < "$OUT/bin/R")" -le $((16 * 1024 * 1024)) ] || fail "R is over the 16 MiB the kernel loads"
NONOS_MUSL="$MUSL" bash "$HERE/suite/build.sh" nonos "$RB" "$OUT/bin/r-test" >> "$OUT/native"
(cd "$ROOT/tools" && python3 -m nonos_r.pack "$OUT/share/r-test.pack" --tree "$HR" \
	--cases "$HERE/suite/cases.txt" --home "$RB") >> "$OUT/native"
echo "nonos_r: $OUT/bin/R and $OUT/bin/r-test for $NONOS_R_ARCH by flang $FLANG_VERSION; $(tr '\n' ' ' < "$OUT/native")"
