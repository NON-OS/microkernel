#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The host R and the Linux reference build of r-test.
#   bash userland/nonos_r/suite/host.sh SRC OUT [r]
# SRC is the directory python3 -m nonos_r printed. The host R is the same
# tarball configured for the build machine with the options of
# configure.args, the C compiler of the shell over its glibc and
# $NONOS_FLANG, linked with the flang-rt of the shell (NONOS_FLANG_RT_HOST);
# it is built once in OUT/host-r, and makes tests/isas-tests.R from its
# .Rin as the .Rin.R rule of tests/Makefile.common does. With r, that is
# all; otherwise the runner of suite/ is then linked against its libR.a as
# OUT/host-r-test, with its pack OUT/host-r-test.pack, for test/run.sh
# to run.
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
R1="$(cd "$HERE/.." && pwd)"
ROOT="$(cd "$R1/../.." && pwd)"
[ "$#" -ge 2 ] || { echo "usage: host.sh SRC OUT [r]" >&2; exit 2; }
SRC="$(cd "$1" && pwd)"
mkdir -p "$2"
OUT="$(cd "$2" && pwd)"
JOBS="${JOBS:-2}"
fail() { echo "nonos_r host: $*" >&2; exit 1; }
[ -n "${NONOS_FLANG:-}" ] || fail "NONOS_FLANG is unset: the flang of the development shell"
[ -n "${NONOS_FLANG_RT_HOST:-}" ] || fail "NONOS_FLANG_RT_HOST is unset: the flang-rt of the shell"
. "$R1/flang.sh"
HR="$OUT/host-r"
LIBS="$OUT/host-libs"
# One time for every time the make of R writes into its library, so two
# builds of r-test pack the same bytes. The Built: line of each package, in
# DESCRIPTION and Meta/package.rds, takes it as PKG_BUILT_STAMP
# (share/make/basepkg.mk), else the clock; the make of tools installs its
# description a second time without it, so that one is installed again here
# with it. stamp.patch writes it where R calls Sys.time() as it builds, and
# the fonts of grDevices are compressed with no name or time (gzip -n).
STAMP="1980-01-01 00:00:02 UTC"
# R reads time zones with its own code from the zoneinfo its make unpacks
# with unzip (share/Makefile.in); with no unzip that tree is missing, the
# docs step of the make stops on UTC, and the pack carries no zoneinfo.
command -v unzip > /dev/null || fail "no unzip: the make of R unpacks its zoneinfo with it"
if [ ! -x "$HR/bin/exec/R" ]; then
	CC="${HOST_CC:-cc}" bash "$R1/libs.sh" "$SRC" "$LIBS" host
	rm -rf "$HR"
	cp -a "$SRC/R-4.6.2" "$HR"
	# The same port of how R starts a program as the R for NONOS (proc.c).
	bash "$R1/port.sh" "$HR"
	patch -p1 --forward --batch --no-backup-if-mismatch -s -d "$HR" < "$R1/stamp.patch" ||
		fail "stamp.patch does not apply to $HR"
	# Each file it changes keeps the time the tarball gives it: the help of
	# Rd2HTML records the time of its source.
	sed -n 's|^+++ b/||p' "$R1/stamp.patch" | while read -r f; do
		touch -r "$SRC/R-4.6.2/$f" "$HR/$f" || fail "no $f in $SRC/R-4.6.2"
	done
	mapfile -t args < <(grep -v '^#' "$R1/configure.args" | grep -v '^cross ' | grep .)
	# The flang of the shell is unwrapped: its link names the glibc loader
	# of the build machine, and its runtime is named in FLIBS.
	host_fc="$NONOS_FLANG -Wl,--dynamic-linker=/lib64/ld-linux-x86-64.so.2"
	(cd "$HR" && PATH="$LIBS/bin:$PATH" ./configure "${args[@]}" \
		CC="${HOST_CC:-cc}" CXX="${HOST_CXX:-c++}" FC="$host_fc" \
		FLIBS="-L$NONOS_FLANG_RT_HOST -lflang_rt.runtime -lm" \
		CPPFLAGS="-I$LIBS/include" LDFLAGS="-L$LIBS/lib" \
		CURL_CONFIG="$LIBS/bin/curl-config" PCRE2_CONFIG="$LIBS/bin/pcre2-config" PKG_CONFIG=false) \
		> "$OUT/host-configure.log" 2>&1 || { tail -n 30 "$OUT/host-configure.log" >&2; config_log "$HR"; fail "the configure of the host R failed"; }
	grep -qx '#define HAVE_PCRE2 1' "$HR/src/include/config.h" || fail "the configure of the host R found no pcre2"
	(cd "$HR" && nice -n 10 make -j"$JOBS" PKG_BUILT_STAMP="$STAMP" R_GZIPCMD="$(command -v gzip) -n") > "$OUT/host-make.log" 2>&1 ||
		{ tail -n 30 "$OUT/host-make.log" >&2; fail "the make of the host R failed"; }
	(cd "$HR/src/library/tools" && echo "tools:::.install_package_description('.', '$HR/library/tools', '$STAMP')" |
		R_DEFAULT_PACKAGES=NULL "$HR/bin/R" --vanilla --no-echo > /dev/null) ||
		fail "the description of tools was not installed again with the stamp"
fi
[ -x "$HR/bin/R" ] || fail "no $HR/bin/R"
for d in "$HR"/library/*/DESCRIPTION; do
	! grep '^Built:' "$d" | grep -qv "; $STAMP; " || fail "$d records another build time than $STAMP: remove $HR to build it again"
done
"$HR/bin/R" --vanilla -s -e 'options(warn = 2); stopifnot(format(as.POSIXct(0, tz = "UTC"), "%Z") == "UTC")' \
	> /dev/null 2>&1 || fail "the host R cannot resolve the time zone UTC from $HR/share/zoneinfo"
ISAS="$HR/tests/isas-tests.R"
if [ ! -f "$ISAS" ]; then
	(cd "$HR/tests" && R_DEFAULT_PACKAGES= LC_ALL=C "$HR/bin/R" --vanilla < isas-tests.Rin > /dev/null) ||
		fail "the host R did not make isas-tests.R"
	[ -f "$ISAS" ] || fail "isas-tests.Rin made no isas-tests.R"
fi
echo "nonos_r host: $HR/bin/R, $(cd "$HR" && bin/R --version | head -n 1)"
[ "${3:-}" = r ] && exit 0
bash "$HERE/build.sh" host "$HR" "$OUT/host-r-test"
python3 -m nonos_r.pack "$OUT/host-r-test.pack" --tree "$HR" --cases "$HERE/cases.txt"
echo "nonos_r host: $OUT/host-r-test and $OUT/host-r-test.pack"
