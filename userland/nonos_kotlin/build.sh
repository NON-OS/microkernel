#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# kotlin-test for the Java runtime of userland/nonos_java, built on the
# build machine:
#   userland/nonos_kotlin/build.sh [OUT]
# 1. the pinned Kotlin compiler and the boot JDK of tools/nonos_java,
#    fetched into NONOS_SRC_CACHE (default target/src-cache), each refused
#    unless its sha256 is the pinned one, and unpacked under OUT (default
#    target/nonos_kotlin); NONOS_BOOT_JDK names another JDK home to run on;
# 2. kotlinc, run by the java of that JDK, compiles suite/*.kt with every
#    warning an error into OUT/image/kotlin-test.jar, and the standard
#    library of the same release is copied beside it as kotlin-stdlib.jar;
#    OUT/image/SHA256SUMS holds the sha256 of both;
# 3. the Linux reference: kotlin-test run on that JDK, its records in
#    OUT/kotlin-test.linux.log, held to test/kotlin-test.expected.
# OUT/image is what a capsule carries beside hello.jar of
# userland/nonos_java/test/java-test.steps (README.md, "The booted run").
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "${1:-$ROOT/target/nonos_kotlin}"
OUT="$(cd "${1:-$ROOT/target/nonos_kotlin}" && pwd)"
mkdir -p "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
CACHE="$(cd "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" && pwd)"
fail() { echo "nonos_kotlin build: $*" >&2; exit 1; }
free_gb="$(df -Pk "$OUT" | awk 'NR == 2 { print int($4 / 1048576) }')"
[ "$free_gb" -ge 2 ] || fail "$free_gb GB free under $OUT, 2 GB needed"

KOTLINC="$(cd "$ROOT/tools" && python3 -m nonos_kotlin compiler "$OUT" --cache "$CACHE")"
BOOT="${NONOS_BOOT_JDK:-$(cd "$ROOT/tools" && python3 -m nonos_kotlin bootjdk "$OUT" --cache "$CACHE")}"
[ -x "$BOOT/bin/java" ] || fail "no java under $BOOT"

rm -rf "$OUT/image" "$OUT/run"
mkdir -p "$OUT/image" "$OUT/run"
JAVACMD="$BOOT/bin/java" bash "$KOTLINC/bin/kotlinc" -Werror -no-reflect -jvm-target 25 \
	-d "$OUT/image/kotlin-test.jar" "$HERE"/suite/*.kt > "$OUT/kotlinc.log" 2>&1 ||
	{ tail -20 "$OUT/kotlinc.log" >&2; fail "kotlinc refused suite/"; }
install -m 0644 "$KOTLINC/lib/kotlin-stdlib.jar" "$OUT/image/kotlin-stdlib.jar"
(cd "$OUT/image" && sha256sum kotlin-stdlib.jar kotlin-test.jar > SHA256SUMS)

status=0
(cd "$OUT/image" && KOTLIN_TEST_ROOT="$OUT/run" "$BOOT/bin/java" -cp kotlin-stdlib.jar:kotlin-test.jar KotlinTest) \
	> "$OUT/kotlin-test.linux.log" 2> "$OUT/kotlin-test.linux.err" || status=$?
grep -E '^(PASS|FAIL|CRASH|SUMMARY) ' "$OUT/kotlin-test.linux.log" > "$OUT/kotlin-test.records" || true
diff -u "$HERE/test/kotlin-test.expected" "$OUT/kotlin-test.records" ||
	fail "the Linux records are not test/kotlin-test.expected (exit $status)"
[ "$status" -eq 0 ] || fail "kotlin-test exited $status on Linux"
echo "nonos_kotlin build: kotlin-stdlib.jar $(stat -c %s "$OUT/image/kotlin-stdlib.jar") bytes," \
	"kotlin-test.jar $(stat -c %s "$OUT/image/kotlin-test.jar") bytes; Linux reference $(tail -1 "$OUT/kotlin-test.records")"
