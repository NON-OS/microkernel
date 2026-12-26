#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The suite of QuickJS-ng itself, the one its `make test` runs, laid out as
# the test262 tool carries it (qjs_suite.c):
#
#   userland/nonos_js/test262/qjs-suite.sh DL SUITE
#
# Each file qjs-tests.txt names is taken from DL/qjs, or fetched there from
# the v0.15.1 tag, and held to its sha256. SUITE gets the tests under test/,
# where tools/nonos_test262 names a failing test from, and tests.conf with
# its paths moved there to match.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
DL="${1:?DL}/qjs"
SUITE="${2:?SUITE}"
TAG="https://raw.githubusercontent.com/quickjs-ng/quickjs/v0.15.1"
rm -rf "$SUITE"
mkdir -p "$SUITE/test"
grep -v '^#' "$HERE/qjs-tests.txt" | while read -r sum path; do
	case "$path" in
		tests.conf | tests/*) ;;
		*) echo "qjs-suite.sh: $path is outside the suite" >&2; exit 1 ;;
	esac
	mkdir -p "$(dirname "$DL/$path")"
	[ -f "$DL/$path" ] || { curl -fsSL --retry 5 --retry-delay 10 -o "$DL/$path.part" "$TAG/$path"; mv "$DL/$path.part" "$DL/$path"; }
	echo "$sum  $DL/$path" | sha256sum -c --quiet -
	case "$path" in
		tests.conf) sed -e 's#^testdir=tests$#testdir=test#' -e 's#^tests/#test/#' "$DL/$path" > "$SUITE/tests.conf" ;;
		*) mkdir -p "$(dirname "$SUITE/test/${path#tests/}")"; cp "$DL/$path" "$SUITE/test/${path#tests/}" ;;
	esac
done
grep -qx 'testdir=test' "$SUITE/tests.conf" || { echo "qjs-suite.sh: tests.conf names no testdir=tests" >&2; exit 1; }
echo "qjs-suite: $SUITE ($(find "$SUITE/test" -type f | wc -l) files)"
