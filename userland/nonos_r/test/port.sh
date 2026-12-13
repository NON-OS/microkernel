#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The port of how R starts a program (userland/nonos_r/proc.c), checked on
# the build machine:
#   bash userland/nonos_r/test/port.sh [nonos_r-out] HOST-CC
# OUT (default target/nonos_r) is the build of build.sh; HOST-CC is the
# host-cc of userland/nonos_lua/test/host-musl.sh, over the stock musl.
# R (src/main/Rmain.o and the archives of OUT/R-nonos/r-test.link, the
# objects of NONOS) is linked with that musl and test/refuse.c, which
# refuses every start as NONOS refuses one to r-test, and runs port.R:
# utils and stats load, system, system(intern = TRUE), both with a
# timeout, and pipe() give status 127 and no R error, and the temporary
# directory of R is gone after it (R_unlink, no rm), and no refused start
# leaves a descriptor open. Then the same link with sysutils.c, platform.c
# and sys-unix.c of the release in place of the ported ones must fail
# port.R: the port is what makes it pass. Last the host R of OUT (the
# port, every start made) runs signals.R: the child of a timeout variant
# starts with the signal mask and the ignored signals of the release.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ "$#" -eq 2 ] || { echo "usage: port.sh nonos_r-out HOST-CC" >&2; exit 2; }
OUT="$(cd "$1" && pwd)"
HCC="$2"
RB="$OUT/R-nonos"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
fail() { echo "nonos_r port: $*" >&2; exit 1; }
[ -f "$RB/r-test.link" ] && [ -f "$RB/src/main/Rmain.o" ] || fail "no $RB: run build.sh first"
[ -f "${NONOS_RT:-}" ] || fail "NONOS_RT must name the builtins archive"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mapfile -t link < <(grep -vx -- -lm "$RB/r-test.link")

# A run of port.R by the program $1: 0 when it printed its line, ended with
# status 0 and left nothing in its temporary directory.
run() {
	local t="$WORK/tmp.$2"
	mkdir -p "$t"
	(cd "$WORK" && env -u LANG -u LC_ALL -u LANGUAGE R_HOME="$RB" TMPDIR="$t" R_DEFAULT_PACKAGES=NULL \
		"$1" --vanilla --no-echo -f "$HERE/port.R") > "$WORK/out.$2" 2>&1 || return 1
	grep -q '^port: utils and stats loaded' "$WORK/out.$2" && [ -z "$(ls -A "$t")" ]
}

"$HCC" -o "$WORK/R-port" "$RB/src/main/Rmain.o" "${link[@]}" "$HERE/refuse.c" "$NONOS_RT" ||
	fail "R over the stock musl did not link"
run "$WORK/R-port" port || { cat "$WORK/out.port" >&2; fail "port.R failed with every start refused"; }

# The release files in place of the ported ones, compiled as make compiles them.
SRC="$OUT/r/src/R-4.6.2"
read -r -a cflags < <(sed -n 's/^CFLAGS = //p' "$RB/Makeconf")
read -r -a pic < <(sed -n 's/^CPICFLAGS = //p' "$RB/Makeconf")
read -r -a cpp < <(sed -n 's/^\(CURL_\)\{0,1\}CPPFLAGS = //p' "$RB/Makeconf" | paste -sd' ')
cp "$RB/lib/libR.a" "$WORK/libR.a"
for f in main/sysutils main/platform unix/sys-unix; do
	o="$WORK/$(basename "$f").o"
	"$MUSL/nonos-cc" -I"$RB/src/include" -I"$SRC/src/${f%%/*}" -I"$SRC/src/extra" -I"$SRC/src/nmath" \
		-DHAVE_CONFIG_H "${cpp[@]}" "${cflags[@]}" "${pic[@]}" \
		-c "$SRC/src/$f.c" -o "$o" || fail "the release $f.c did not compile"
	llvm-ar r "$WORK/libR.a" "$o"
done
"$HCC" -o "$WORK/R-release" "$RB/src/main/Rmain.o" "${link[@]/#$RB\/lib\/libR.a/$WORK/libR.a}" \
	"$HERE/refuse.c" "$NONOS_RT" || fail "R with the release files did not link"
! run "$WORK/R-release" release || fail "port.R passed without the port: the check holds nothing"
(cd "$WORK" && env -u LANG -u LC_ALL -u LANGUAGE "$OUT/host-r/bin/R" --vanilla --no-echo -f "$HERE/signals.R") \
	> "$WORK/out.signals" 2>&1 || { cat "$WORK/out.signals" >&2; fail "signals.R failed on the host R"; }
echo "nonos_r port: with every start refused, utils and stats load and each start is status 127;" \
	"without the port, port.R fails: $(grep -m 1 -E 'Error|port:' "$WORK/out.release" || echo "no line");" \
	"$(cat "$WORK/out.signals")"
