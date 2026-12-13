#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The matcher of the runner (suite/check.h) against FileCheck of LLVM, on
# the Linux reference that suite/host.sh links: each run line runs alone
# (a batch of one case), and its output must pass FileCheck with the test
# file as lit runs it, `FileCheck TEST < OUTPUT`, where the runner records
# PASS (the file of NAME#K is NAME). Then each output is held to the CHECK lines of the next run line by
# match.c (check.h alone) and by FileCheck, which must agree on every pair.
#   bash userland/nonos_swift/test/filecheck.sh [out-dir]
# FILECHECK names the FileCheck (default: FileCheck on PATH).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_swift}" && pwd)"
FC="${FILECHECK:-$(command -v FileCheck || true)}"
fail() { echo "nonos_swift filecheck: $*" >&2; exit 1; }
[ -n "$FC" ] && [ -x "$FC" ] || fail "no FileCheck: set FILECHECK"
. "$HERE/../swift.sh"
PROGRAM="$OUT/suite/swift-embedded-test-linux"
[ -x "$PROGRAM" ] || fail "no Linux reference in $OUT: run suite/host.sh first"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mapfile -t names < <(sed -n 's/^run //p' "$HERE/../suite/cases.txt")
for i in "${!names[@]}"; do
	SWIFT_EMBEDDED_TEST_ROOT="$WORK" SWIFT_EMBEDDED_TEST_BATCH=0 "$PROGRAM" "$i" > "$WORK/log" 2>&1 || true
	grep -q "^PASS ${names[$i]}\$" "$WORK/log" || fail "case $i ${names[$i]} is not a PASS of the runner"
	cp "$WORK/swift-embedded-test.out" "$WORK/$i.out"
	"$FC" "$NONOS_SWIFT_SRC/test/embedded/${names[$i]%#*}" < "$WORK/$i.out" > /dev/null 2>&1 ||
		fail "FileCheck refuses the output of ${names[$i]}, which the runner passes"
done
# The cross pairs: the output of case I against the directives of case I+1.
cc -O2 -std=c99 -Wall -Werror -I"$HERE/../suite" -o "$WORK/match" "$HERE/match.c"
refused=0
for i in "${!names[@]}"; do
	j=$(((i + 1) % ${#names[@]}))
	test_file="$NONOS_SWIFT_SRC/test/embedded/${names[$j]%#*}"
	(cd "$ROOT/tools" && python3 -m nonos_swift.checks "$test_file") > "$WORK/checks"
	runner=pass fc=pass
	"$WORK/match" "$WORK/checks" "$WORK/$i.out" 2> /dev/null || runner=fail
	"$FC" "$test_file" < "$WORK/$i.out" > /dev/null 2>&1 || fc=fail
	[ "$runner" = "$fc" ] ||
		fail "the runner says $runner and FileCheck $fc for ${names[$j]} on the output of ${names[$i]}"
	[ "$fc" = pass ] || refused=$((refused + 1))
done
echo "nonos_swift filecheck: ${#names[@]} outputs pass both, ${#names[@]} cross pairs agree, $refused of them refused by both"
