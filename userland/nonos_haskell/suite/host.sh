#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of haskell-test: the objects build.sh compiled for the
# NONOS program, linked with the stock musl the NONOS C library is made
# from (userland/nonos_lua/test/host-musl.sh) and run on this host, round
# after round until the summary:
#   bash userland/nonos_haskell/suite/host.sh [OUT] > userland/nonos_haskell/test/haskell-test.expected
# OUT defaults to target/nonos_haskell, the x86_64 build of build.sh, with
# suite/build.sh run in it. The records (SKIP, PASS, FAIL, CRASH,
# SUMMARY; no RUN or BATCH) go to the standard output; how each round
# went, to the standard error.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_haskell}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_haskell suite host: $*" >&2; exit 1; }
[ -x "$OUT/ghc" ] || fail "$OUT holds no build of build.sh"
HCC="$(bash "$ROOT/userland/nonos_haskell/test/host-cc.sh" "$WORK")"
PROGRAM="$(HASKELL_TEST_CC="$HCC" bash "$HERE/build.sh" "$OUT")"
mkdir "$WORK/place"
export LANG=C HASKELL_TEST_ROOT="$WORK/place"
: > "$WORK/log"
how=0
for round in $(seq 1 40); do
	echo "nonos_haskell suite host: round $round, haskell-test $how" >&2
	"$PROGRAM" $how >> "$WORK/log" 2> "$WORK/err" || true
	[ ! -e "$WORK/place/haskell-test.done" ] || break
	how=resume
done
[ -e "$WORK/place/haskell-test.done" ] || { tail -n 20 "$WORK/log" >&2; fail "no summary after $round rounds"; }
grep -E '^(SKIP|PASS|FAIL|CRASH|SUMMARY) ' "$WORK/log"
