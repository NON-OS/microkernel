#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The files erlang-test carries, laid out in WORK/stage, with the Erlang of
# host.sh, HOST (its build tree):
#   bash userland/nonos_erlang/suite/stage.sh HOST WORK
# Every module of lib/stdlib/test and erts/emulator/test (the emulator
# ones last, as random_iolist of both is the larger there) is compiled with
# debug_info into WORK/list; erlang_test_list.erl lists the cases of every
# suite there but those of left_out.txt; tools/nonos_erlang/select.py makes
# the case list of that listing, which must be cases.txt here. The stage:
# bin/start_clean.boot, inetrc, lib/APP/ebin of kernel, stdlib and compiler
# with the include directory of each that has one (for include_lib), the
# runner in suite/, the test modules in test/ with the data directory of
# each suite that has a case to run, and cases.txt; every beam file with
# its debug information and documentation stripped (beam_lib).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HB="$(cd "$1" && pwd)"
mkdir -p "$2"
W="$(cd "$2" && pwd)"
export PATH="$HB/bin:$PATH"
fail() { echo "nonos_erlang suite: $*" >&2; exit 1; }
DIRS=(lib/stdlib/test erts/emulator/test)
rm -rf "$W/list" "$W/tools" "$W/stage"
mkdir -p "$W/list" "$W/tools" "$W/stage/bin" "$W/stage/suite" "$W/stage/test"
for d in "${DIRS[@]}"; do
	erlc +debug_info -I "$HB/lib" -I "$HB/$d" -o "$W/list" "$HB/$d"/*.erl > "$W/list.log" 2>&1 ||
		{ tail -n 20 "$W/list.log" >&2; fail "the modules of $d do not compile"; }
done
mapfile -t left < <(grep -v '^#' "$HERE/left_out.txt" | cut -d: -f1 | sed 's/$/_SUITE/')
mapfile -t suites < <(cd "$W/list" && ls -- *_SUITE.beam | sed 's/\.beam$//' |
	grep -vxF -f <(printf '%s\n' "${left[@]}"))
erlc -o "$W/tools" "$HERE/erlang_test_list.erl"
erl -noshell -pa "$W/tools" -pa "$W/list" -run erlang_test_list main "$W/listing" "$W/list" \
	"${suites[@]}" > "$W/listing.log" 2>&1 || { tail -n 20 "$W/listing.log" >&2; fail "the listing failed"; }
for app in kernel stdlib compiler; do
	mkdir -p "$W/stage/lib/$app/ebin"
	cp "$HB/lib/$app/ebin"/*.beam "$HB/lib/$app/ebin"/*.app "$W/stage/lib/$app/ebin/"
	if [ -d "$HB/lib/$app/include" ]; then cp -R "$HB/lib/$app/include" "$W/stage/lib/$app/"; fi
done
ls "$W/stage/lib"/*/ebin "$HB/erts/preloaded/ebin" | sed -n 's/\.beam$//p' | sort -u > "$W/modules"
(cd "$ROOT/tools" && python3 -m nonos_erlang.select "$W/listing" "$W/modules") > "$W/cases.txt"
cmp -s "$W/cases.txt" "$HERE/cases.txt" ||
	fail "$W/cases.txt, the case list of this release, is not cases.txt of $HERE"
cp "$HB/bin/start_clean.boot" "$W/stage/bin/"
erlc -o "$W/stage/suite" $(ls "$HERE"/*.erl | grep -v '/erlang_test_list\.erl$')
cp "$W/list"/*.beam "$W/stage/test/"
for s in $(sed -n 's/^run \([^/]*\).*/\1/p' "$HERE/cases.txt" | sort -u); do
	for d in "${DIRS[@]}"; do
		if [ -d "$HB/$d/${s}_data" ]; then cp -R "$HB/$d/${s}_data" "$W/stage/test/"; fi
	done
done
cp "$HERE/cases.txt" "$HERE/inetrc" "$W/stage/"
erl -noshell -eval 'beam_lib:strip_files(filelib:wildcard("'"$W"'/stage/**/*.beam")), halt().'
echo "$W/stage"
