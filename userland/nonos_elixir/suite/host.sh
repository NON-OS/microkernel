#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of elixir-test: the runner and the files of the
# NONOS program, linked in the build of userland/nonos_erlang/host.sh (the
# same Erlang/OTP release over the stock musl the NONOS C library is made
# from) and run on this host, round after round until the summary:
#   bash userland/nonos_elixir/suite/host.sh [HOST [OUT]] > userland/nonos_elixir/test/elixir-test.expected
# HOST defaults to target/erlang-host, OUT, where ../build.sh compiles
# Elixir, to target/nonos_elixir. The records (SKIP, PASS, FAIL, TIMEOUT,
# CRASH, SUMMARY; no RUN or BATCH) go to the standard output; how each
# round went, to the standard error.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "${1:-$ROOT/target/erlang-host}")"
E="$(HOST="${1:-$ROOT/target/erlang-host}" bash "$ROOT/userland/nonos_elixir/build.sh" "${2:-$ROOT/target/nonos_elixir}")"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_elixir suite host: $*" >&2; exit 1; }
bash "$HERE/stage.sh" "$HB" "$E" "$WORK" > /dev/null
(cd "$ROOT/tools" && python3 -m nonos_elixir.pack "$WORK/elixir-test.pack" --stage "$WORK/stage") >&2
TARGET="$(cd "$HB/erts/emulator" && ls -d -- *-linux-musl)"
make -C "$HB/erts/emulator" -f "$TARGET/Makefile" -f "$HERE/elixir-test.mk" TYPE=opt FLAVOR=emu \
	TARGET="$TARGET" ERL_TOP="$HB" ELIXIR_TEST_DIR="$WORK" "$WORK/elixir-test" > "$WORK/make.log" 2>&1 ||
	{ tail -n 20 "$WORK/make.log" >&2; fail "elixir-test did not link"; }
mkdir "$WORK/place"
export LANG=C ELIXIR_TEST_ROOT="$WORK/place"
: > "$WORK/log"
how=0
for round in $(seq 1 40); do
	echo "nonos_elixir suite host: round $round, elixir-test $how" >&2
	"$WORK/elixir-test" $how >> "$WORK/log" 2> "$WORK/err" < /dev/null || true
	[ ! -e "$WORK/place/elixir-test.done" ] || break
	how=resume
done
[ -e "$WORK/place/elixir-test.done" ] || { tail -n 20 "$WORK/log" >&2; fail "no summary after $round rounds"; }
grep -E '^(SKIP|PASS|FAIL|TIMEOUT|CRASH|SUMMARY) ' "$WORK/log"
