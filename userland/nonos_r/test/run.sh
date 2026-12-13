#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# R for NONOS, checked on the build machine:
#   bash userland/nonos_r/test/run.sh [nonos_r-out]
# OUT (default target/nonos_r) is the build of build.sh. R and r-test are
# static PIEs with relative relocations alone and every trap in the NONOS
# C library (tools/nonos-native-check). The same objects and archives are
# then linked with the stock musl (suite/build.sh probe, the host-cc of
# userland/nonos_lua/test/host-musl.sh) and the first run line of
# cases.txt is run from the pack of OUT under the probe of
# userland/nonos_lua/test/probe.sh, held to the calls the NONOS C library
# has a case for: it must PASS, leave no call without a case and meet no
# refusal but clone, the posix_spawn of the stock musl that the port of how
# R starts a program (proc.c) makes, which reads as status 127; port.sh
# then checks the port with every start refused. Last the Linux reference:
# suite/host.sh links r-test against the host R, and each process of the
# run, one file each, runs under
# strace -f -e trace=clone,clone3,fork,vfork,execve,execveat: a run line
# during which a process starts a program that test/starts.allowed does not
# hold, or makes a process that runs none, fails here
# (tools/nonos_r/starts.py, native-runtimes-r-runner.md),
# and the records must be those of r-test.expected (the BATCH lines, with
# the seconds of each file, left out of the compare). The probe predicts a
# booted run and is no evidence of one; nothing here runs a NONOS program.
# Results are kept in OUT/test.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
R1="$(cd "$HERE/.." && pwd)"
ROOT="$(cd "$R1/../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_r}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_r test: $*" >&2; exit 1; }
command -v strace > /dev/null || fail "no strace: the Linux reference runs under it"
KEPT="$OUT/test"
rm -rf "$KEPT"
mkdir -p "$KEPT"
for p in R r-test; do
	[ -f "$OUT/bin/$p.full" ] || fail "no $OUT/bin/$p.full: run build.sh first"
	bash "$ROOT/tools/nonos-native-check" program x86_64 "$OUT/bin/$p.full" "$MUSL" > "$KEPT/$p.native" ||
		fail "$p is refused"
done

# The call probe: the first run line, then its verdict, each a process.
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_R_HOST:-$ROOT/target/nonos_r-host}/musl")"
PROBE_CC="$HCC" bash "$R1/suite/build.sh" probe "$OUT/R-nonos" "$WORK/r-test" > /dev/null
first="$(awk '$1 == "run" { print $2; exit }' "$R1/suite/cases.txt")"
mkdir -p "$WORK/probe" "$WORK/root"
for arg in "" resume; do
	(cd "$WORK/root" && env -u LANG -u LC_ALL R_TEST_ROOT="$WORK/root" R_TEST_PACK="$OUT/share/r-test.pack" \
		bash "$ROOT/userland/nonos_lua/test/probe.sh" "$WORK/probe" "$WORK/r-test" $arg) \
		>> "$KEPT/probed" 2>> "$KEPT/probed.err" || true
done
cp "$WORK/probe/unanswered" "$WORK/probe/refused" "$KEPT/" 2> /dev/null || true
# The starts of the port (proc.c) are posix_spawn, which the stock musl
# makes by clone: the probe refuses it, as NONOS refuses the start of r-test,
# and R reads status 127. Any other refusal fails.
touch "$WORK/probe/refused"
starts="$(awk '$1 == "clone" { print $3 }' "$WORK/probe/refused")"
probe="$first PASS under the probe, ${starts:-0} refused by clone, each a start, and no other call refused"
grep -q "^PASS $first " "$KEPT/probed" || probe="$first did not PASS under the probe ($KEPT/probed)"
[ ! -s "$WORK/probe/unanswered" ] || probe="$probe; no case for: $(paste -sd';' "$WORK/probe/unanswered")"
! grep -qv '^clone ' "$WORK/probe/refused" || probe="$probe; refused: $(grep -v '^clone ' "$WORK/probe/refused" | paste -sd';')"

# The port of how R starts a program, with every start refused (port.sh).
bash "$HERE/port.sh" "$OUT" "$HCC" > "$KEPT/port" 2>&1 || { cat "$KEPT/port" >&2; fail "the port check failed"; }

# The Linux reference, one process a file, each under strace.
(cd "$ROOT/tools" && bash "$R1/suite/host.sh" "$OUT/r/src" "$OUT") > "$KEPT/host.log" 2>&1 ||
	{ tail -n 20 "$KEPT/host.log" >&2; fail "the host r-test did not build"; }
mkdir -p "$WORK/ref"
# The which program configure found for the host R (the path Sys.which runs).
WHICH="$(sed -n "s/^ac_cv_path_WHICH=//p" "$OUT/host-r/config.log" | tr -d "'")"
[ -n "$WHICH" ] || fail "no ac_cv_path_WHICH in $OUT/host-r/config.log"
run() { # N ARG: one process of the reference, its trace in WORK/trace.N
	(cd "$WORK/ref" && env -u LANG -u LC_ALL -u LANGUAGE R_TEST_ROOT="$WORK/ref" \
		R_TEST_PACK="$OUT/host-r-test.pack" R_TEST_HOME="$OUT/host-r" LD_LIBRARY_PATH="$OUT/host-r/lib" \
		timeout 1800 strace -f -qq -s 256 -e trace=clone,clone3,fork,vfork,execve,execveat -o "$WORK/trace.$1" \
		"$OUT/host-r-test" $2) > "$WORK/out.$1" 2>&1 || true
	cat "$WORK/out.$1" >> "$KEPT/r-test.log"
	(cd "$ROOT/tools" && python3 -m nonos_r.starts "$WORK/trace.$1" "$HERE/starts.allowed" "$WHICH") \
		> "$WORK/bad.$1" || echo "$(sed -n 's/^RUN [0-9]* //p' "$WORK/out.$1"): $(paste -sd' ' "$WORK/bad.$1")" >> "$KEPT/starts"
}
run 0 ""
for n in $(seq 1 100); do
	grep -q '^SUMMARY' "$KEPT/r-test.log" && break
	run "$n" resume
done
grep -E '^(PASS|FAIL|CRASH|TIMEOUT|SKIP|BATCH|SUMMARY) ' "$KEPT/r-test.log" > "$KEPT/r-test"
verdicts() { grep -Ev '^BATCH ' "$1"; }
diff -u <(verdicts "$HERE/r-test.expected") <(verdicts "$KEPT/r-test") > "$KEPT/r-test.diff" ||
	fail "the Linux reference is not r-test.expected: $KEPT/r-test.diff"
[ ! -s "$KEPT/starts" ] || fail "run lines that start a program the port does not: $(paste -sd';' "$KEPT/starts")"
case "$probe" in
	*"no other call refused") ;;
	*) fail "$probe" ;;
esac
echo "nonos_r test: R and r-test native; $probe; $(tail -n 1 "$KEPT/port" | sed 's/^nonos_r port: //')" \
	"Linux reference, no start but those of the port:" \
	"$(tail -n 1 "$KEPT/r-test")"
