#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner of ocaml-test held to its fixture on the build machine:
#   bash userland/nonos_ocaml/suite/check.sh [OUT]
# fixture/ is a tree in the shape of the release with cases.txt; wrap.py
# and compile.sh make the program of it with the cross compiler of OUT
# (default target/nonos_ocaml, x86_64), linked with the stock musl
# (userland/nonos_lua/test/host-musl.sh). Held: the records of a first run
# and a resume are fixture/records.expected (a pass, an output that
# differs, an exit, an exception, at_exit functions run last registered
# first with Testing of its own, an open box of the formatter flushed,
# standard error kept and standard input empty, the settings of the
# collector, its memory profile, the state of Random, the recording of
# backtraces and the margin put back for the next case, a domain a case
# leaves running named in a LEFT record, a case that ends
# the process charged as a CRASH on the resume); the output of an
# exception as the runtime writes it; a batch stop; a start from case N; a
# resume after the summary; the refusal of a case N past the list, and of
# a program that holds a case more than the list it carries.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_ocaml}" && pwd)"
FIX="$HERE/fixture"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_ocaml suite check: $*" >&2; exit 1; }
[ "$(cat "$OUT/cross/.nonos-arch" 2>/dev/null)" = x86_64 ] || fail "$OUT is not an x86_64 build of build.sh"
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_OCAML_HOST:-$ROOT/target/nonos_ocaml-host}/musl")"
mkdir "$WORK/src" "$WORK/place"
(cd "$ROOT/tools" && python3 -m nonos_ocaml.wrap "$WORK/src" --tree "$FIX" --cases "$FIX/cases.txt" >/dev/null &&
	python3 - "$FIX" "$WORK/ocaml-test.pack" "$WORK/short.pack" <<'PY'
import os, sys
from nonos_ocaml.pack import pack
from nonos_ocaml.wrap import runs
fix, out, short = sys.argv[1:]
listed = open(os.path.join(fix, "cases.txt"), "rb").read()
refs = []
for name in runs(listed.decode()):
    ref = os.path.join(fix, "testsuite", "tests", name[:-3] + ".reference")
    refs.append((name[:-3] + ".reference", open(ref, "rb").read() if os.path.exists(ref) else b""))
open(out, "wb").write(pack([("cases.txt", listed)] + refs))
# The list without its last run line, for a program that holds one case more.
open(short, "wb").write(pack([("cases.txt", listed[:listed.rindex(b"run ")])] + refs))
PY
)
OPT="$OUT/cross/bin/ocamlopt.opt"
bash "$HERE/compile.sh" "$WORK/src" "$OPT" "$HCC" "$WORK/short.pack" "$WORK/short" "$HCC"
bash "$HERE/compile.sh" "$WORK/src" "$OPT" "$HCC" "$WORK/ocaml-test.pack" "$WORK/ocaml-test" "$HCC"
export OCAML_TEST_ROOT="$WORK/place"
# Every run reads a line on its own standard input, which no case may see.
echo "the standard input of the runner" > "$WORK/stdin"
exec < "$WORK/stdin"
P="$WORK/ocaml-test"
records() { grep -E '^(SKIP|PASS|FAIL|CRASH|LEFT|SUMMARY|BATCH) ' "$@" || true; }

"$P" > "$WORK/first" 2>&1 || true
"$P" resume > "$WORK/second" 2>&1 || true
records "$WORK/first" "$WORK/second" -h | diff -u "$FIX/records.expected" - || fail "the records are not records.expected"
"$P" resume > "$WORK/again" 2>&1 || fail "a resume after the summary failed"
grep -qx 'SUMMARY total 13 pass 8 fail 3 crash 1 timeout 0 skip 1' "$WORK/again" || fail "a resume after the summary did not say it again"
! grep -q '^RUN ' "$WORK/again" || fail "a resume after the summary ran again"

OCAML_TEST_BATCH=0 "$P" 3 > "$WORK/one" 2>&1 || true
[ "$(records "$WORK/one")" = "SKIP basic/z_left.ml: a skip of the list, said on the first run
FAIL basic/d_raise.ml (exit 2: Fatal error: exception T_basic_d_raise.F(_).Mine(4))
BATCH stops before 4 basic/e_at_exit.ml: run ocaml-test resume" ] || fail "a start from 3 with a batch of 0: $(paste -sd'|' "$WORK/one")"
printf 'Fatal error: exception T_basic_d_raise.F(_).Mine(4)\n' | cmp -s - "$WORK/place/ocaml-test/ocaml-test.out" ||
	fail "an exception is written as: $(cat "$WORK/place/ocaml-test/ocaml-test.out")"
OCAML_TEST_BATCH=0 "$P" resume > "$WORK/next" 2>&1 || true
[ "$(records "$WORK/next")" = "PASS basic/e_at_exit.ml
BATCH stops before 5 basic/f_stdin.ml: run ocaml-test resume" ] || fail "a resume after a batch: $(paste -sd'|' "$WORK/next")"
if "$P" 13 > "$WORK/past" 2>&1; then fail "a start past the list was taken"; fi
grep -q 'usage: ocaml-test \[resume | N\], N from 0 to 12' "$WORK/past" || fail "a start past the list: $(cat "$WORK/past")"
mkdir "$WORK/short-place"
if OCAML_TEST_ROOT="$WORK/short-place" "$WORK/short" > "$WORK/short.out" 2>&1; then fail "a list shorter than the program was taken"; fi
grep -qx 'ocaml-test: the program holds 12 cases, the list 11' "$WORK/short.out" || fail "a short list: $(cat "$WORK/short.out")"
echo "nonos_ocaml suite check: records.expected, an exception written as the runtime writes it, a batch," \
	"a start from N, a resume after the summary, a start past the list and a list short of the program hold"
