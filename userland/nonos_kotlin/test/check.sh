#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner of kotlin-test held on the build machine, after build.sh:
#   bash userland/nonos_kotlin/test/check.sh [OUT]
# OUT (default target/nonos_kotlin) holds image/ and the boot JDK build.sh
# unpacked (NONOS_BOOT_JDK names another). Held: a whole run leaves the
# place done; a resume after the summary runs nothing; a batch of 0 seconds
# from case 3 runs one case and stops, the place reading the next case with
# the pass counted; a resume goes on from the next one; a case found
# running in the place file is charged as a CRASH on the resume and the run
# goes on after it; a start at the end of the list gives the summary alone;
# a start past the list and a word that is not a number are refused with
# the usage; the file cases leave nothing under the root.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_kotlin}" && pwd)"
BOOT="${NONOS_BOOT_JDK:-$(cd "$ROOT/tools" && python3 -m nonos_kotlin bootjdk "$OUT" --cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_kotlin check: $*" >&2; exit 1; }
[ -f "$OUT/image/kotlin-test.jar" ] || fail "no image/kotlin-test.jar under $OUT: run build.sh first"
(cd "$OUT/image" && sha256sum -c --quiet SHA256SUMS) || fail "image/ is not what SHA256SUMS names"
export KOTLIN_TEST_ROOT="$WORK"
kt() { (cd "$OUT/image" && "$BOOT/bin/java" -cp kotlin-stdlib.jar:kotlin-test.jar KotlinTest "$@" 2> /dev/null); }
records() { grep -E '^(RUN|PASS|FAIL|CRASH|BATCH|SUMMARY) ' || true; }
name() { grep -E '^(PASS|FAIL) ' "$HERE/kotlin-test.expected" | sed -n "$(($1 + 1))s/^[A-Z]* //p"; }
total="$(sed -n 's/^SUMMARY total \([0-9]*\) .*/\1/p' "$HERE/kotlin-test.expected")"

kt > "$WORK/whole" || fail "a whole run failed"
kt resume > "$WORK/again" || fail "a resume after the summary failed"
[ "$(records < "$WORK/again")" = "$(grep '^SUMMARY total ' "$HERE/kotlin-test.expected")" ] ||
	fail "a resume after the summary: $(paste -sd'|' "$WORK/again")"
[ "$(cat "$WORK/kotlin-test.at")" = "$(printf '%6d %c %6d %6d %6d' "$total" d "$total" 0 0)" ] ||
	fail "the place after a whole run: $(cat "$WORK/kotlin-test.at")"

KOTLIN_TEST_BATCH=0 kt 3 > "$WORK/one" || fail "a batch from 3 failed"
[ "$(records < "$WORK/one")" = "RUN 3 $(name 3)
PASS $(name 3)
BATCH stops before 4 $(name 4): run java-test kotlin resume" ] || fail "a batch of 0 from 3: $(paste -sd'|' "$WORK/one")"
# The place case 3 left when it ended: case 4 next, one pass counted.
[ "$(cat "$WORK/kotlin-test.at")" = "$(printf '%6d %c %6d %6d %6d' 4 n 1 0 0)" ] ||
	fail "the place after a batch from 3: $(cat "$WORK/kotlin-test.at")"
KOTLIN_TEST_BATCH=0 kt resume > "$WORK/next" || fail "a resume after a batch failed"
[ "$(records < "$WORK/next")" = "RUN 4 $(name 4)
PASS $(name 4)
BATCH stops before 5 $(name 5): run java-test kotlin resume" ] || fail "a resume after a batch: $(paste -sd'|' "$WORK/next")"

# The place case 7 leaves while it runs, the seven before it passed, as if it
# had ended the process.
printf '%6d %c %6d %6d %6d\n' 7 r 7 0 0 > "$WORK/kotlin-test.at"
KOTLIN_TEST_BATCH=0 kt resume > "$WORK/crash" || fail "a resume after a crash failed"
[ "$(records < "$WORK/crash")" = "CRASH $(name 7) (it ended the process or was stopped)
RUN 8 $(name 8)
PASS $(name 8)
BATCH stops before 9 $(name 9): run java-test kotlin resume" ] || fail "a resume after a crash: $(paste -sd'|' "$WORK/crash")"
status=0
kt resume > "$WORK/rest" || status=$?
[ "$status" -eq 1 ] || fail "a run with a crash exited $status"
[ "$(records < "$WORK/rest" | tail -1)" = "SUMMARY total $total pass $((total - 1)) fail 0 crash 1 timeout 0 skip 0" ] ||
	fail "the summary after a crash: $(tail -1 "$WORK/rest")"

kt "$total" > "$WORK/end" || fail "a start at the end failed"
[ "$(records < "$WORK/end")" = "SUMMARY total $total pass 0 fail 0 crash 0 timeout 0 skip 0" ] ||
	fail "a start at the end: $(paste -sd'|' "$WORK/end")"
for bad in "$((total + 1))" x; do
	status=0
	kt "$bad" > "$WORK/bad" || status=$?
	[ "$status" -eq 2 ] && grep -qx "kotlin-test: usage: java-test kotlin \[resume | N\], N from 0 to $total" "$WORK/bad" ||
		fail "the start $bad was taken: $(paste -sd'|' "$WORK/bad")"
done
[ ! -e "$WORK/kotlin-test-files" ] || fail "the file cases left kotlin-test-files under the root"
echo "nonos_kotlin check: $total cases; the place after a run and after a case, a resume after the summary," \
	"a batch from 3, a resume after it, a CRASH charged on the resume, a start at the end, and two refused starts hold"
