#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of ocaml-test: the objects build.sh compiled for the
# NONOS program, linked with the stock musl the NONOS C library is made
# from (userland/nonos_lua/test/host-musl.sh) and run on this host, round
# after round until the summary:
#   bash userland/nonos_ocaml/suite/host.sh [OUT] > userland/nonos_ocaml/test/ocaml-test.expected
# OUT defaults to target/nonos_ocaml, the x86_64 build of build.sh, with
# suite/build.sh run in it. The records (SKIP, PASS, FAIL, CRASH,
# SUMMARY; no RUN or BATCH) go to the standard output; how each round
# went, to the standard error. With OCAML_TEST_PROBE=1 each round runs
# under the call probe of userland/nonos_lua/test/probe.sh, held to the
# calls the NONOS C library has a case for: a prediction of a booted run,
# never a reference; a call left without a case fails it, and the
# refusals met are said on the standard error.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_ocaml}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_ocaml suite host: $*" >&2; exit 1; }
[ "$(cat "$OUT/cross/.nonos-arch" 2>/dev/null)" = x86_64 ] || fail "$OUT is not an x86_64 build of build.sh"
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_OCAML_HOST:-$ROOT/target/nonos_ocaml-host}/musl")"
PROGRAM="$(OCAML_TEST_CC="$HCC" bash "$HERE/build.sh" "$OUT")"
mkdir "$WORK/place"
export LANG=C OCAML_TEST_ROOT="$WORK/place"
: > "$WORK/log"
how=0
probe=()
[ "${OCAML_TEST_PROBE:-0}" != 1 ] || probe=(bash "$ROOT/userland/nonos_lua/test/probe.sh" "$WORK/probe")
mkdir "$WORK/probe"
: > "$WORK/unanswered"
: > "$WORK/refused"
for round in $(seq 1 40); do
	echo "nonos_ocaml suite host: round $round, ocaml-test $how" >&2
	"${probe[@]}" "$PROGRAM" $how >> "$WORK/log" 2> "$WORK/err" || true
	if [ ${#probe[@]} != 0 ]; then
		cat "$WORK/probe/unanswered" >> "$WORK/unanswered"
		awk '{print $1, $2}' "$WORK/probe/refused" >> "$WORK/refused"
	fi
	[ ! -e "$WORK/place/ocaml-test.done" ] || break
	how=resume
done
[ -e "$WORK/place/ocaml-test.done" ] || { tail -n 20 "$WORK/log" >&2; fail "no summary after $round rounds"; }
[ ! -s "$WORK/unanswered" ] || fail "calls the NONOS C library does not answer: $(sort -u "$WORK/unanswered" | paste -sd';')"
[ ${#probe[@]} = 0 ] || echo "nonos_ocaml suite host: refused under the probe: $(sort -u "$WORK/refused" | paste -sd,)" >&2
grep -E '^(SKIP|PASS|FAIL|CRASH|SUMMARY) ' "$WORK/log"
