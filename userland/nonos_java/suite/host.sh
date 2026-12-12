#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of java-test, on the boot JDK of tools/nonos_java/pins.py:
#   bash userland/nonos_java/suite/host.sh WORK
# The cases as build.sh makes them for NONOS (nonos_java.jtreg, classes.sh),
# the image as jlink.sh links it, but from the jmods of the boot JDK, and
# the files of the pack laid out under WORK/place (nonos_java.pack --lay);
# then the runner, as runner.c starts it there, until its SUMMARY, its
# verdicts held to ../test/java-test.expected. With NONOS_KOTLIN_IMAGE
# naming OUT/image of userland/nonos_kotlin/build.sh, its jars are laid out
# too and KotlinTest runs on the same image, held to
# userland/nonos_kotlin/test/kotlin-test.expected. JAVA_TEST_UPDATE=1
# writes the reference instead of holding the run to it. The reference
# runs the VM in mixed mode; JAVA_TEST_XINT=1 runs it with -Xint instead,
# which interprets every method as the Zero VM does, holds the verdicts
# to the same file but for the VM name of the version record, and reports
# how many seconds the rounds took.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ $# -eq 1 ] || { echo "usage: host.sh WORK" >&2; exit 2; }
mkdir -p "$1"
WORK="$(cd "$1" && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
fail() { echo "nonos_java suite host: $*" >&2; exit 1; }
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS
BOOT="$(cd "$ROOT/tools" && python3 -m nonos_java bootjdk "$WORK/boot" --cache "$CACHE")"
(cd "$ROOT/tools" && python3 -m nonos_java.jtreg "$WORK/tree" --cache "$CACHE") > /dev/null
bash "$HERE/classes.sh" "$BOOT" "$WORK/tree" "$WORK/suite" > /dev/null
bash "$HERE/jlink.sh" "$BOOT" "$BOOT/jmods" "$WORK/jdk" > /dev/null
rm -rf "$WORK/place" "$WORK/root"
mkdir -p "$WORK/root"
(cd "$ROOT/tools" && python3 -m nonos_java.pack "$WORK/place" --jdk "$WORK/jdk" --suite "$WORK/suite" \
	${NONOS_KOTLIN_IMAGE:+--kotlin "$NONOS_KOTLIN_IMAGE"} --lay) > /dev/null
export JAVA_TEST_ROOT="$WORK/root" KOTLIN_TEST_ROOT="$WORK/root"
verdicts() { grep -E '^(PASS|FAIL|CRASH|SUMMARY) ' "$1" || true; }
xint=()
same() { cat; }
if [ "${JAVA_TEST_XINT:-}" = 1 ]; then
	[ "${JAVA_TEST_UPDATE:-}" != 1 ] || fail "JAVA_TEST_XINT=1 writes no reference"
	xint=(-Xint)
	same() { sed -E 's/^(PASS version) \(.*\)$/\1/'; }
fi

# Round after round, as the booted run goes, until the summary.
: > "$WORK/linux.log"
start=$SECONDS
for round in $(seq 1 20); do
	(cd "$WORK/place" && "$WORK/jdk/bin/java" "${xint[@]}" --add-opens=java.base/java.lang=ALL-UNNAMED \
		-cp java-test.jar:hello.jar nonos.javatest.JavaTest resume) >> "$WORK/linux.log" 2> "$WORK/stderr.log" || true
	grep -q '^SUMMARY total' "$WORK/linux.log" && break
done
took=$((SECONDS - start))
grep -q '^SUMMARY total' "$WORK/linux.log" || fail "no SUMMARY after 20 rounds: $(tail -3 "$WORK/linux.log")"
EXPECTED="$HERE/../test/java-test.expected"
if [ "${JAVA_TEST_UPDATE:-}" = 1 ]; then
	verdicts "$WORK/linux.log" > "$EXPECTED"
fi
diff -u <(same < "$EXPECTED") <(verdicts "$WORK/linux.log" | same) || fail "the run differs from $EXPECTED"
summary="$(grep '^SUMMARY total' "$WORK/linux.log")"
kotlin=""
if [ -n "${NONOS_KOTLIN_IMAGE:-}" ]; then
	(cd "$WORK/place" && "$WORK/jdk/bin/java" -cp kotlin-stdlib.jar:kotlin-test.jar KotlinTest) \
		> "$WORK/kotlin.log" 2>> "$WORK/stderr.log" || true
	diff -u "$ROOT/userland/nonos_kotlin/test/kotlin-test.expected" <(verdicts "$WORK/kotlin.log") ||
		fail "kotlin-test on the image of java-test differs from kotlin-test.expected"
	kotlin="; kotlin-test on the same image: $(grep '^SUMMARY total' "$WORK/kotlin.log")"
fi
echo "nonos_java suite host: lib/modules $(wc -c < "$WORK/jdk/lib/modules") bytes; Linux reference $summary$kotlin; ${xint[*]:-mixed mode} ${took} s"
