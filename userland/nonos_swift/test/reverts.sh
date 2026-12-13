#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Each rule of the runner undone in a copy of suite/, one at a time, and
# suite/check.sh run over the copy: each must make its records differ
# from the fixture (caught).
#   bash userland/nonos_swift/test/reverts.sh
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SUITE="$(cd "$HERE/../suite" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
# FILE, the text of the rule, the text that undoes it; one revert a line.
REVERTS="check.h	if (!find(out, to, from, t, len, &s, &e)) {	if (!find(out, to, from, t, len, &s, &e) && 0) {
check.h	d[0] == 'N' ? (next <= n && s >= next && s <= line_end(out, n, next) ? 0 : -1)	d[0] == 'N' ? 0
check.h	(last != (size_t)-1 && s <= last ? 0 : -1)	0
check.h	found = next < n && out[next] == '\n' ? 0 : -1;	found = 0;
check.h	while (o < n && (out[o] == ' ' || out[o] == '\t')) o++;	o++;
case.h	if (code != 0) {	if (0) {
case.h	dup2(fd, 1) >= 0	1
runner.c	first && i < swift_n_skips	0 && i < swift_n_skips"
caught=0 total=0
while IFS=$'\t' read -r file rule undone; do
	total=$((total + 1))
	rm -rf "$WORK/suite"
	cp -r "$SUITE" "$WORK/suite"
	python3 -c 'import sys
p, old, new = sys.argv[1:4]
s = open(p).read()
if s.count(old) != 1:
    sys.exit(f"reverts: {old!r} is not once in {p}")
open(p, "w").write(s.replace(old, new))' "$WORK/suite/$file" "$rule" "$undone"
	# Caught only by the records: a copy that does not build proves nothing.
	if bash "$SUITE/check.sh" "$WORK/suite" > "$WORK/log" 2>&1 || ! grep -q 'records differ' "$WORK/log"; then
		echo "nonos_swift reverts: NOT caught: $file: $rule" >&2
	else
		caught=$((caught + 1))
	fi
done <<< "$REVERTS"
echo "nonos_swift reverts: $caught of $total caught"
[ "$caught" = "$total" ]
