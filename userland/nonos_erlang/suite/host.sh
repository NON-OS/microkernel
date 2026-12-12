#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of erlang-test: the runner and the cases of the NONOS
# program, linked in the build of userland/nonos_erlang/host.sh (the same
# release over the stock musl the NONOS C library is made from) and run on
# this host, round after round until the summary:
#   bash userland/nonos_erlang/suite/host.sh [HOST] > userland/nonos_erlang/test/erlang-test.expected
# HOST defaults to target/erlang-host. The records (SKIP, PASS, FAIL,
# TIMEOUT, CRASH, SUMMARY; no RUN or BATCH) go to the standard output; how
# each round went, to the standard error. The call probe of
# userland/nonos_lua/test/probe.sh does not run it: the stock musl starts
# the threads of the emulator with clone, which the probe refuses as the
# NONOS C library does (../calls.md says how NONOS starts them).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "${1:-$ROOT/target/erlang-host}")"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_erlang suite host: $*" >&2; exit 1; }
bash "$HERE/stage.sh" "$HB" "$WORK" > /dev/null
(cd "$ROOT/tools" && python3 -m nonos_erlang.pack "$WORK/erlang-test.pack" --stage "$WORK/stage") >&2
TARGET="$(cd "$HB/erts/emulator" && ls -d -- *-linux-musl)"
make -C "$HB/erts/emulator" -f "$TARGET/Makefile" -f "$HERE/erlang-test.mk" TYPE=opt FLAVOR=emu \
	TARGET="$TARGET" ERL_TOP="$HB" ERLANG_TEST_DIR="$WORK" "$WORK/erlang-test" > "$WORK/make.log" 2>&1 ||
	{ tail -n 20 "$WORK/make.log" >&2; fail "erlang-test did not link"; }
mkdir "$WORK/place"
export LANG=C ERLANG_TEST_ROOT="$WORK/place"
: > "$WORK/log"
how=0
for round in $(seq 1 60); do
	echo "nonos_erlang suite host: round $round, erlang-test $how" >&2
	"$WORK/erlang-test" $how >> "$WORK/log" 2> "$WORK/err" < /dev/null || true
	[ ! -e "$WORK/place/erlang-test.done" ] || break
	how=resume
done
[ -e "$WORK/place/erlang-test.done" ] || { tail -n 20 "$WORK/log" >&2; fail "no summary after $round rounds"; }
grep -E '^(SKIP|PASS|FAIL|TIMEOUT|CRASH|SUMMARY) ' "$WORK/log"
