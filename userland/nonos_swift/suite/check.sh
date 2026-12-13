#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner over fixture/cases.c, linked with the C compiler of the build
# machine: a run from case 0, then resumes until the summary, whose
# records must be fixture/records.expected line for line.
#   bash userland/nonos_swift/suite/check.sh [suite-dir]
# SUITE-DIR (default this directory) names the runner sources to check:
# test/reverts.sh points it at a copy with one rule undone.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
SUITE="$(cd "${1:-$HERE}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
cc -O2 -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror -I"$SUITE" -I"$ROOT/userland/nonos_perl/suite" \
	-o "$WORK/runner" "$SUITE/runner.c" "$HERE/fixture/cases.c"
mkdir "$WORK/place"
how=0
for round in 1 2 3; do
	SWIFT_EMBEDDED_TEST_ROOT="$WORK/place" "$WORK/runner" $how >> "$WORK/log" 2>&1 || true
	[ ! -e "$WORK/place/swift-embedded-test.done" ] || break
	how=resume
done
grep -E '^(SKIP|RUN|PASS|FAIL|CRASH|SUMMARY) ' "$WORK/log" > "$WORK/records" || true
diff -u "$HERE/fixture/records.expected" "$WORK/records" >&2 ||
	{ echo "nonos_swift suite check: the records differ from fixture/records.expected" >&2; exit 1; }
echo "nonos_swift suite check: $(tail -n 1 "$WORK/records")"
