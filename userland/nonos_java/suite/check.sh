#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# java-test held on the build machine, with no JDK build for NONOS:
#   bash userland/nonos_java/suite/check.sh
# The runner (*.java), compiled by classes.sh over fixture/ and run by the
# boot JDK (NONOS_BOOT_JDK, else the pinned one fetched into
# NONOS_SRC_CACHE): the records of fixture/records.expected, a run that a
# case ended and the resume that charges it as a CRASH; a resume after the
# summary runs nothing; a batch of 0 s from case 2 runs one case, a resume
# goes on from the next; a start at the end gives the summary alone; a
# start past it and a word that is no number are refused. Then runner.c,
# compiled by the C compiler of the build machine (CC) and linked by
# relink.py in place of the main of a stand-in launcher (fixture/launcher.c)
# from a link command in the form OpenJDK keeps: the pack placed, an empty
# jdk/bin/java, JAVA_HOME, the directory and the arguments of the java
# suite and of the Kotlin one; the Kotlin suite refused when the pack has
# no jars for it, a pack missing or cut short refused, each with status 2.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_java suite check: $*" >&2; exit 1; }
JDK="${NONOS_BOOT_JDK:-$(cd "$ROOT/tools" && python3 -m nonos_java bootjdk "$WORK/boot" --cache "$CACHE")}"
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS

bash "$HERE/classes.sh" "$JDK" "$HERE/fixture" "$WORK/suite" > /dev/null
mkdir -p "$WORK/img/lib" "$WORK/img/bin" "$WORK/kt"
echo modules > "$WORK/img/lib/modules"
echo "a program of the build machine" > "$WORK/img/bin/java"
P="$WORK/place"
(cd "$ROOT/tools" && python3 -m nonos_java.pack "$P" --jdk "$WORK/img" --suite "$WORK/suite" --lay) > /dev/null
[ ! -e "$P/jdk/bin" ] && [ -f "$P/jdk/lib/modules" ] || fail "the pack carries the bin/ of the image or no lib/modules"
export JAVA_TEST_ROOT="$WORK"
jt() { (cd "$P" && "$JDK/bin/java" --add-opens=java.base/java.lang=ALL-UNNAMED -cp java-test.jar:hello.jar \
	nonos.javatest.JavaTest "$@" 2> /dev/null); }
records() { grep -E '^(RUN|PASS|FAIL|CRASH|BATCH|SUMMARY) ' | sed 's/^PASS version (.*)$/PASS version/' || true; }
at() { printf '%6d %c %6d %6d %6d' "$@"; }

status=0
jt > "$WORK/whole" || status=$?
[ "$status" = 3 ] || fail "the run that Exit ends: status $status, wanted 3"
jt resume >> "$WORK/whole" || true
diff -u "$HERE/fixture/records.expected" <(records < "$WORK/whole") || fail "the records differ from records.expected"
grep -q '^PASS version (OpenJDK 64-Bit .* VM, ' "$WORK/whole" || fail "the version case names no VM"
! grep -q "pass prints" "$WORK/whole" || fail "a test printed into the records"
[ "$(cat "$WORK/java-test.at")" = "$(at 8 d 5 2 1)" ] || fail "the place after the run: $(cat "$WORK/java-test.at")"
[ "$(jt resume | records)" = "SUMMARY total 8 pass 5 fail 2 crash 1 timeout 0 skip 0" ] || fail "a resume after the summary did not say it again"

JAVA_TEST_BATCH=0 jt 2 > "$WORK/one" || true
[ "$(records < "$WORK/one")" = "RUN 2 jtreg/fix/Pass.java#1
PASS jtreg/fix/Pass.java#1
BATCH stops before 3 jtreg/fix/Pass.java#2: run java-test resume" ] || fail "a batch of 0 from 2: $(paste -sd'|' "$WORK/one")"
[ "$(cat "$WORK/java-test.at")" = "$(at 3 n 1 0 0)" ] || fail "the place after a batch: $(cat "$WORK/java-test.at")"
[ "$(JAVA_TEST_BATCH=0 jt resume | records)" = "RUN 3 jtreg/fix/Pass.java#2
PASS jtreg/fix/Pass.java#2
BATCH stops before 4 jtreg/fix/Resource.java: run java-test resume" ] || fail "a resume after a batch"
[ "$(jt 8 | records)" = "SUMMARY total 8 pass 0 fail 0 crash 0 timeout 0 skip 0" ] || fail "a start at the end"
for bad in 9 x; do
	[ "$(jt "$bad")" = "java-test: usage: java-test [resume | N], N from 0 to 8" ] || fail "a start at $bad was not refused"
done

# runner.c in place of the main of a stand-in launcher.
CC="${CC:-cc}"
L="$WORK/launcher"
mkdir -p "$L"
"$CC" -c -o "$L/main.o" "$HERE/fixture/launcher.c"
printf '%q -o %q %q\n' "$CC" "$L/java" "$L/main.o" > "$L/BUILD_LAUNCHER_java_run_ld.cmdline"
"$CC" -c -O1 -Wall -Werror -I "$ROOT/userland/nonos_ruby/suite" -DJAVA_TEST_PACK="\"$WORK/java-test.pack\"" \
	-DJAVA_TEST_PLACE="\"$WORK/c\"" -o "$WORK/runner.o" "$HERE/runner.c"
(cd "$ROOT/tools" && python3 -m nonos_java.relink "$L" "$WORK/runner.o" "$WORK/java-test") > /dev/null
pack() { (cd "$ROOT/tools" && python3 -m nonos_java.pack "$WORK/java-test.pack" --jdk "$WORK/img" --suite "$WORK/suite" "$@") > /dev/null; }
run() { status=0; "$WORK/java-test" "$@" > "$WORK/c.out" || status=$?; }
pack
run resume
[ "$status" = 7 ] && [ "$(cat "$WORK/c.out")" = "home $WORK/c/jdk
program $WORK/c/jdk/bin/java empty
cwd $WORK/c
arg --add-opens=java.base/java.lang=ALL-UNNAMED
arg -cp
arg java-test.jar:hello.jar
arg nonos.javatest.JavaTest
arg resume" ] || fail "the java suite: status $status, $(paste -sd'|' "$WORK/c.out")"
cmp -s "$WORK/c/jtreg/cases.txt" "$HERE/fixture/cases.txt" || fail "the pack was not placed"
run kotlin 3
[ "$status" = 2 ] && grep -q "^java-test: the pack carries no Kotlin suite: kotlin-test.jar: " "$WORK/c.out" ||
	fail "the Kotlin suite with no jars: status $status, $(cat "$WORK/c.out")"
echo stdlib > "$WORK/kt/kotlin-stdlib.jar" && echo suite > "$WORK/kt/kotlin-test.jar"
pack --kotlin "$WORK/kt"
run kotlin 3
[ "$status" = 7 ] && [ "$(grep '^arg' "$WORK/c.out" | paste -sd' ')" = \
	"arg -cp arg kotlin-stdlib.jar:kotlin-test.jar arg KotlinTest arg 3" ] || fail "the Kotlin suite: $(cat "$WORK/c.out")"
head -c 4096 "$WORK/java-test.pack" > "$WORK/cut" && mv "$WORK/cut" "$WORK/java-test.pack"
run
[ "$status" = 2 ] && grep -q "^java-test: could not place the pack under $WORK/c: Invalid argument" "$WORK/c.out" ||
	fail "a pack cut short: status $status, $(cat "$WORK/c.out")"
rm "$WORK/java-test.pack"
run
[ "$status" = 2 ] && grep -q "^java-test: could not read the pack $WORK/java-test.pack: No such file" "$WORK/c.out" ||
	fail "no pack: status $status, $(cat "$WORK/c.out")"
echo "nonos_java suite check: $(grep -c '^RUN' "$HERE/fixture/records.expected") fixture records, the place, batch," \
	"resume, crash and refused starts hold; runner.c relinked: the pack placed, the java and Kotlin arguments, 4 refusals"
