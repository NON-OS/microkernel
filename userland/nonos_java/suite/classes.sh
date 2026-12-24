#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The class files java-test carries, compiled by the javac of a JDK of the
# build machine (the boot JDK of tools/nonos_java/pins.py):
#   bash userland/nonos_java/suite/classes.sh JDK TREE OUT
# TREE is what python3 -m nonos_java.jtreg wrote (test/jdk and cases.txt).
# OUT gets java-test.jar (the runner, *.java here), hello.jar (Hello of
# test/Hello.java), hello.expected, jtreg/cases.txt, the files of the tree
# a test reads (TREE/src, and TREE/test but its .java files) under jtreg/,
# and jtreg/classes/PATH for
# each test PATH of cases.txt: that test compiled alone, with the directory
# of its file as the source path, as jtreg compiles a test that names no
# @build, into a directory of its own, so two tests of one class name in
# two directories stay apart. Every warning of the runner is an error.
set -euo pipefail
[ $# -eq 3 ] || { echo "usage: classes.sh JDK TREE OUT" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
JDK="$1" TREE="$(cd "$2" && pwd)" OUT="$3"
fail() { echo "nonos_java suite classes: $*" >&2; exit 1; }
# The time every entry of the two jars records. jar stamps an entry with
# the time its class file was written unless it is given one, so two builds
# of these sources gave two packs, and the kernel refused the pack of the
# build it did not take its records from. The earliest time jar takes.
JAR_DATE=1980-01-01T00:00:02Z
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS
[ -x "$JDK/bin/javac" ] || fail "no javac under $JDK"
[ -f "$TREE/cases.txt" ] || fail "no cases.txt under $TREE: run python3 -m nonos_java.jtreg first"
rm -rf "$OUT/build" "$OUT/jtreg" "$OUT/java-test.jar" "$OUT/hello.jar"
mkdir -p "$OUT/build/runner" "$OUT/build/hello" "$OUT/jtreg/classes"
OUT="$(cd "$OUT" && pwd)"

"$JDK/bin/javac" -Xlint:all -Werror -encoding UTF-8 -d "$OUT/build/runner" "$HERE"/*.java ||
	fail "the runner does not compile"
"$JDK/bin/jar" --create --date="$JAR_DATE" --file "$OUT/java-test.jar" -C "$OUT/build/runner" .
"$JDK/bin/javac" -encoding UTF-8 -d "$OUT/build/hello" "$HERE/../test/Hello.java" || fail "Hello does not compile"
"$JDK/bin/jar" --create --date="$JAR_DATE" --file "$OUT/hello.jar" -C "$OUT/build/hello" .
cp "$HERE/../test/hello.expected" "$OUT/hello.expected"
cp "$TREE/cases.txt" "$OUT/jtreg/cases.txt"
[ ! -d "$TREE/src" ] || cp -r "$TREE/src" "$OUT/jtreg/src"
(cd "$TREE" && find test -type f ! -name '*.java' -print0 | xargs -0 -r cp --parents -t "$OUT/jtreg")

tests=0
for path in $(awk '$1 == "run" {print $2}' "$TREE/cases.txt" | sort -u); do
	dest="$OUT/jtreg/classes/${path%.java}"
	mkdir -p "$dest"
	"$JDK/bin/javac" -nowarn -encoding UTF-8 -sourcepath "$TREE/test/jdk/$(dirname "$path")" -d "$dest" \
		"$TREE/test/jdk/$path" > "$OUT/build/javac.log" 2>&1 ||
		{ cat "$OUT/build/javac.log" >&2; fail "$path does not compile"; }
	tests=$((tests + 1))
done
rm -rf "$OUT/build"
echo "nonos_java suite classes: java-test.jar, hello.jar and $tests jtreg tests in $OUT"
