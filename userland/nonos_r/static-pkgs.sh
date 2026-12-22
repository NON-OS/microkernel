#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The base packages and modules with native code as archives linked into
# one program, as NONOS has no shared objects:
#   bash userland/nonos_r/static-pkgs.sh shlib BINDIR
#     writes BINDIR/nonos-shlib, the SHLIB_LD and DYLIB_LD the configure of
#     R is given: in place of a shared object -o OUT it writes OUT as an
#     archive of the objects it was given, the libraries named left to the
#     link of the program.
#   bash userland/nonos_r/static-pkgs.sh make RB
#     makes the code of each of PACKAGES in the R tree RB with nonos-shlib,
#     into RB/library/NAME/libs/NAME.so.
#   bash userland/nonos_r/static-pkgs.sh collect RB LIBS FLANG_RT
#     takes the archives of PACKAGES and MODULES out of the R tree RB
#     (into RB/static), leaves an empty file at the path of each package
#     so that library.dynam finds it (dynload.c answers the path), and
#     writes RB/r-test.link, one argument a line, the link of R and r-test:
#     libR.a whole, R_init_NAME of each entry of dynload.c held, the
#     archives, LAPACK, BLAS, flang-rt (FLANG_RT) and the libraries of
#     LIBS (libs.sh).
set -euo pipefail
PACKAGES="stats utils methods graphics grDevices grid splines tools"
# The module internet is left out: it links libcurl, OpenSSL and their
# 5 MB, which take R past the 16 MiB the kernel loads, and r-test holds no
# network capability. configure still needs libcurl (libs.sh).
MODULES="lapack"
fail() { echo "nonos_r static-pkgs: $*" >&2; exit 1; }
case "${1:-}" in
shlib)
	[ "$#" -eq 2 ] || fail "usage: static-pkgs.sh shlib BINDIR"
	mkdir -p "$2"
	# The bash of the build, not /usr/bin/env: the nix sandbox has none.
	sh_path="$(command -v bash)" || fail "no bash to run nonos-shlib"
	printf '#!%s\n' "$sh_path" > "$2/nonos-shlib"
	cat >> "$2/nonos-shlib" <<'SH'
# A shared object of R for NONOS, written as an archive (static-pkgs.sh).
set -euo pipefail
out=""
objs=()
while [ "$#" -gt 0 ]; do
	case "$1" in
	-o) out="$2"; shift ;;
	*.o) objs+=("$1") ;;
	esac
	shift
done
[ -n "$out" ] && [ "${#objs[@]}" -gt 0 ] || { echo "nonos-shlib: no -o or no object" >&2; exit 1; }
rm -f "$out"
exec llvm-ar rcD "$out" "${objs[@]}"
SH
	chmod +x "$2/nonos-shlib" ;;
make)
	[ "$#" -eq 2 ] || fail "usage: static-pkgs.sh make RB"
	for p in $PACKAGES; do
		(cd "$2/src/library/$p/src" && nice -n 10 make -j"${JOBS:-2}") || fail "the code of $p did not make"
	done
	;;
collect)
	[ "$#" -eq 4 ] || fail "usage: static-pkgs.sh collect RB LIBS FLANG_RT"
	RB="$(cd "$2" && pwd)"
	LIBS="$(cd "$3" && pwd)"
	S="$RB/static"
	mkdir -p "$S"
	take() { # FROM NAME [own]: the archive at FROM into S/libNAME.a
		[ -s "$1" ] || fail "no $1"
		llvm-ar t "$1" > /dev/null 2>&1 || fail "$1 is not an archive of nonos-shlib"
		rm -f "$S/lib$2.a"
		if [ -z "${3:-}" ]; then
			cp "$1" "$S/lib$2.a"
		else
			# A shared object keeps its symbols to itself: stats and grid
			# both define getListElement. Each symbol the archive defines
			# but R_init_NAME takes the prefix NAME__, in its definition
			# and in every use of it there.
			llvm-nm -g --defined-only --format=just-symbols "$1" | grep -vx "R_init_$2" | grep . |
				LC_ALL=C sort -u | sed "s/.*/& ${2}__&/" > "$S/$2.syms"
			llvm-objcopy --redefine-syms="$S/$2.syms" "$1" "$S/lib$2.a" || fail "the symbols of $1 were not renamed"
			rm -f "$S/$2.syms"
		fi
	}
	link=(-Wl,--whole-archive "$RB/lib/libR.a" -Wl,--no-whole-archive)
	for p in $PACKAGES; do
		take "$RB/src/library/$p/src/$p.so" "$p" own
		: > "$RB/library/$p/libs/$p.so"
		link+=("-Wl,--undefined=R_init_$p" "$S/lib$p.a")
	done
	for m in $MODULES; do
		take "$RB/src/modules/$m/$m.so" "$m" own
		link+=("-Wl,--undefined=R_init_$m" "$S/lib$m.a")
	done
	take "$RB/lib/libRlapack.so" Rlapack
	take "$RB/lib/libRblas.so" Rblas
	link+=("$S/libRlapack.a" "$S/libRblas.a")
	link+=("$4" -L"$LIBS/lib" -lpcre2-8 -llzma -lbz2 -lz -lm)
	printf '%s\n' "${link[@]}" > "$RB/r-test.link"
	echo "nonos_r static-pkgs: $(ls "$S" | wc -l) archives, the link in $RB/r-test.link" ;;
*) fail "usage: static-pkgs.sh shlib BINDIR | make RB | collect RB LIBS FLANG_RT" ;;
esac
