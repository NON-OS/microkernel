#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of swift-embedded-test: the objects build.sh made in
# OUT linked with the stock musl of the pinned tarball, built for the build
# machine (userland/nonos_lua/test/host-musl.sh), and run on Linux round
# after round, `resume` after the first, until the summary is written:
#   bash userland/nonos_swift/suite/host.sh [out-dir]   (default target/nonos_swift)
# Prints the SKIP, PASS, FAIL, CRASH and SUMMARY records, the lines of
# ../test/swift-embedded-test.expected.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_swift}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_swift suite host: $*" >&2; exit 1; }
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_SWIFT_HOST:-$ROOT/target/nonos_swift-host}/musl")"
PROGRAM="$(SWIFT_TEST_CC="$HCC" bash "$HERE/build.sh" "$OUT")"
export LANG=C SWIFT_EMBEDDED_TEST_ROOT="$WORK"
: > "$WORK/log"
how=0
for round in $(seq 1 20); do
	echo "nonos_swift suite host: round $round, swift-embedded-test $how" >&2
	"$PROGRAM" $how >> "$WORK/log" 2> "$WORK/err" || true
	[ ! -e "$WORK/swift-embedded-test.done" ] || break
	how=resume
done
[ -e "$WORK/swift-embedded-test.done" ] || { tail -n 20 "$WORK/log" >&2; fail "no summary after $round rounds"; }
grep -E '^(SKIP|PASS|FAIL|CRASH|SUMMARY) ' "$WORK/log"
