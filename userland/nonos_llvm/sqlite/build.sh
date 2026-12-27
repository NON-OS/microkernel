#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The test suite of SQLite itself for cc-test (release row O-R10): what
# clang and ld.lld need to build testfixture, the Tcl interpreter SQLite's
# test scripts run in, and what that suite reads.
#
#   userland/nonos_llvm/sqlite/build.sh OUT [nonos|host]
#
# nonos (the default) builds for NONOS and needs userland/nonos_musl/build.sh
# for x86_64 (target/nonos_musl, or NONOS_MUSL naming its out directory);
# host builds the same for this machine, the Linux reference of cc-test.
# Either way Tcl is built for this machine first: the generators of the
# SQLite build run in it. NONOS_SRC_CACHE is where the pinned files are
# fetched (default target/src-cache), JOBS bounds the compiles. Output:
#   OUT/lib, OUT/include     libtcl8.6.a, libz.a and their headers, which
#                            cc-test carries (tools/nonos_llvm/pack.py --sqlite)
#   OUT/drive/sqlite         the tree the suite is carried on: src/ and ext/
#                            of the release, gen/ (what its build generated
#                            for this target), test/, the Tcl library tcl8.6/,
#                            and cc-args.txt, the arguments clang builds
#                            testfixture with (tools/nonos_llvm/sqlite_args.py)
#   OUT/testfixture          testfixture as SQLite's own makefile built it
#                            here, for NONOS held to tools/nonos-native-check
# The sqlite_cfg.h SQLite generates is of its target, so the drive of one
# mode is not the drive of the other.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(mkdir -p "${1:?name an out directory}" && cd "$1" && pwd)"
MODE="${2:-nonos}"
CACHE="$(mkdir -p "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" && cd "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" && pwd)"
JOBS="${JOBS:-$(nproc)}"
fail() { echo "nonos_llvm sqlite: $*" >&2; exit 1; }
# The toolchain variables of the caller are not this build's: the stdenv
# of nix exports CC, CXX, AR, LD and the rest, and nonos_llvm/build.sh
# names the libc++ directory CXX. None reaches a configure here: each is
# given its compiler below, and finds every other tool on PATH.
unset CC CXX CPP AR AS LD NM RANLIB STRIP OBJCOPY OBJDUMP READELF SIZE STRINGS \
	CFLAGS CXXFLAGS CPPFLAGS LDFLAGS
step() { # LOG COMMAND...: the command, its output in LOG, shown when it fails
	local log="$1"; shift
	"$@" > "$log" 2>&1 || { tail -n 30 "$log" >&2; case " $* " in *configure*) config_log . ;; esac; fail "failed: $*"; }
}

# What autoconf tried last before it stopped: the newest config.log under DIR,
# up to the dump of its variables, which closes it and says nothing of why.
config_log() { # DIR
	local f
	f="$(find "$1" -maxdepth 3 -name config.log -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
	[ -n "$f" ] || return 0
	echo "--- $f" >&2
	sed -n '/^## Cache variables/q;p' "$f" | tail -n 40 >&2
}
case "$MODE" in
nonos)
	MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
	XCC="$MUSL/nonos-cc"
	[ -x "$XCC" ] || fail "$XCC missing: build userland/nonos_musl first"
	CHOST=x86_64-unknown-linux-musl
	CROSS=(--host="$CHOST")
	# Tcl picks its system code by uname, not by --host: on a Mac that is
	# Darwin's (mach/mach_time.h). The target is Linux to the C library. Its
	# configure asks uname again past the cache, so it gets this one.
	TCL_SYSTEM=Linux-6.1
	TARGET_UNAME=1 ;;
host)
	# Position independent: cc-test links them into a static PIE.
	XCC="${HOST_CC:-cc} -fPIE"
	CHOST=
	CROSS=()
	TCL_SYSTEM="$(uname -s)-$(uname -r)"
	TARGET_UNAME= ;;
*) fail "$MODE: not nonos or host" ;;
esac
fetched() { (cd "$ROOT/tools" && python3 -m nonos_llvm fetch "$1" "$CACHE"); }
TCL_TAR="$(fetched tcl)"
SQL_ZIP="$(fetched sqlite-src)"
ZLIB_TAR="$(fetched zlib)"
W="$OUT/work"
rm -rf "$W" "$OUT/lib" "$OUT/include" "$OUT/drive" "$OUT/testfixture"
mkdir -p "$W"
tar -xzf "$TCL_TAR" -C "$W"
tar -xzf "$ZLIB_TAR" -C "$W"
(cd "$W" && unzip -q "$SQL_ZIP")
SQL="$W/$(basename "$SQL_ZIP" .zip)"
TCL="$W/$(basename "$TCL_TAR" -src.tar.gz)"
ZL="$W/$(basename "$ZLIB_TAR" .tar.gz)"

# The tclsh the generators of the SQLite build run in, built by the cc of
# this machine.
mkdir -p "$W/gen-tcl" && cp -R "$TCL/." "$W/gen-tcl/"
(cd "$W/gen-tcl/unix" && CC="${HOST_CC:-cc}" step "$W/gen-tcl.log" ./configure --prefix="$W/gen" --disable-shared &&
	step "$W/gen-tcl-make.log" make -j"$JOBS" binaries libraries &&
	step "$W/gen-tcl-install.log" make install-binaries install-libraries)

# zlib and Tcl for the target. Cross built, Tcl cannot test strtoul and would
# carry its own, which the one of the C library then meets at the link; the
# packages bundled with it build shared libraries, so only its core is built.
(cd "$ZL" && CC="$XCC" CHOST="$CHOST" step "$W/zlib.log" ./configure --static --prefix="$OUT" &&
	step "$W/zlib-make.log" make -j"$JOBS" libz.a && step "$W/zlib-install.log" make install)
TCL_PATH="$PATH"
if [ -n "$TARGET_UNAME" ]; then
	mkdir -p "$W/target-uname"
	cat > "$W/target-uname/uname" <<-'END'
		#!/bin/sh
		case "${1:-}" in
		-r) echo 6.1 ;;
		-m | -p) echo x86_64 ;;
		*) echo Linux ;;
		esac
	END
	chmod +x "$W/target-uname/uname"
	TCL_PATH="$W/target-uname:$PATH"
fi
(cd "$TCL/unix" && PATH="$TCL_PATH" tcl_cv_strtoul_unbroken=ok tcl_cv_sys_version="$TCL_SYSTEM" CC="$XCC" step "$W/tcl.log" \
	./configure "${CROSS[@]}" --prefix="$OUT" --disable-shared &&
	step "$W/tcl-make.log" make -j"$JOBS" binaries libraries &&
	step "$W/tcl-install.log" make install-binaries install-libraries install-headers)

# testfixture, built here by SQLite's own makefile with that Tcl and zlib:
# the generators run in the tclsh above, the Tcl it links is the target one,
# and its compile line is what clang on the target runs again.
mkdir -p "$W/sql" && (cd "$W/sql" && CC="$XCC" step "$W/sql.log" \
	"$SQL/configure" "${CROSS[@]}" --with-tcl="$OUT/lib" --with-tclsh="$W/gen/bin/tclsh8.6" --disable-shared &&
	step "$W/sql-make.log" make -j"$JOBS" testfixture TCL_CONFIG_SH="$OUT/lib/tclConfig.sh" \
	CFLAGS="-I$OUT/include" LDFLAGS.zlib="-L$OUT/lib -lz")
cp "$W/sql/testfixture" "$OUT/testfixture"
[ "$MODE" = host ] || bash "$ROOT/tools/nonos-native-check" program x86_64 "$OUT/testfixture" "$MUSL"

# The drive: the sources by the path the compile line names them, gen/ for
# what the build made, the Tcl library, and the compile line itself.
D="$OUT/drive/sqlite"
mkdir -p "$D/gen"
cp -R "$SQL/src" "$SQL/ext" "$SQL/test" "$D/"
for f in "$W/sql"/*.h "$W/sql/sqlite3.c"; do cp "$f" "$D/gen/"; done
cp -R "$OUT/lib/tcl8.6" "$D/tcl8.6"
(cd "$ROOT/tools" && python3 -m nonos_llvm sqlite-args "$W/sql-make.log" "$SQL" "$W/sql") > "$D/cc-args.txt"
echo "nonos_llvm sqlite: $MODE, $D ($(find "$D" -type f | wc -l) files), $OUT/lib, $OUT/testfixture"
