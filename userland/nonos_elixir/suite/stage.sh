#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The files elixir-test carries, laid out in WORK/stage, with the Erlang of
# userland/nonos_erlang/host.sh, HOST (its build tree), and the Elixir
# ../build.sh compiled with it, ELIXIR (its tree):
#   bash userland/nonos_elixir/suite/stage.sh HOST ELIXIR WORK
# tools/nonos_elixir/select.py makes the file list of the test files of
# ELIXIR/lib/elixir/test/elixir, which must be files.txt here. The stage:
# bin/start_clean.boot, the inetrc of erlang-test, lib/APP/ebin of kernel,
# stdlib and compiler with the include directory of each that has one (for
# Record.extract and include_lib), lib/APP/ebin of elixir, eex, ex_unit and
# logger, lib/elixir/test/elixir but the files the list leaves out, the
# script test_helper.exs requires (lib/elixir/scripts/cover_record.exs),
# CHANGELOG.md, whose examples changelog_test.exs runs, VERSION, which
# system_test.exs reads, the runner in
# suite/ and files.txt. Every beam file is stripped by beam_lib of its
# debug information and keeps its attributes and compile information
# (Attr, CInf); those of Elixir keep their documentation (Docs), which
# tests read with Code.fetch_docs, and the types the checker of Elixir
# infers (ExCk), which the type tests read of the modules of Elixir; the
# protocols of Elixir keep their debug information too (Dbgi), which
# Protocol.consolidate reads.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HB="$(cd "$1" && pwd)"
E="$(cd "$2" && pwd)"
mkdir -p "$3"
W="$(cd "$3" && pwd)"
fail() { echo "nonos_elixir suite: $*" >&2; exit 1; }
S="$W/stage"
rm -rf "$S" "$W/files.txt"
(cd "$ROOT/tools" && python3 -m nonos_elixir.select "$E/lib/elixir/test/elixir") > "$W/files.txt"
cmp -s "$W/files.txt" "$HERE/files.txt" ||
	fail "$W/files.txt, the file list of this release, is not files.txt of $HERE"
mkdir -p "$S/bin" "$S/suite" "$S/lib/elixir/test" "$S/lib/elixir/scripts"
for app in kernel stdlib compiler; do
	mkdir -p "$S/lib/$app/ebin"
	cp "$HB/lib/$app/ebin"/*.beam "$HB/lib/$app/ebin"/*.app "$S/lib/$app/ebin/"
	if [ -d "$HB/lib/$app/include" ]; then cp -R "$HB/lib/$app/include" "$S/lib/$app/"; fi
done
for app in elixir eex ex_unit logger; do
	mkdir -p "$S/lib/$app/ebin"
	cp "$E/lib/$app/ebin"/*.beam "$E/lib/$app/ebin"/*.app "$S/lib/$app/ebin/"
done
cp -R "$E/lib/elixir/test/elixir" "$S/lib/elixir/test/"
sed -n 's/^skip \([^:]*\): .*/\1/p' "$HERE/files.txt" | while read -r f; do rm "$S/lib/elixir/test/elixir/$f"; done
cp "$E/lib/elixir/scripts/cover_record.exs" "$S/lib/elixir/scripts/"
cp "$HB/bin/start_clean.boot" "$S/bin/"
cp "$HERE/files.txt" "$ROOT/userland/nonos_erlang/suite/inetrc" "$E/CHANGELOG.md" "$E/VERSION" "$S/"
"$HB/bin/erlc" -o "$S/suite" "$ROOT/userland/nonos_erlang/suite/erlang_test_sink.erl"
"$HB/bin/erl" -noshell -elixir_root "$E/lib" -pa "$E/lib/elixir/ebin" -s elixir start_cli -extra \
	+elixirc --warnings-as-errors -o "$S/suite" "$HERE"/*.ex > "$W/elixirc.log" 2>&1 < /dev/null ||
	{ tail -n 20 "$W/elixirc.log" >&2; fail "the runner does not compile"; }
"$HB/bin/erl" -noshell -eval 'Ex = filelib:wildcard("'"$S"'/lib/{elixir,eex,ex_unit,logger}/ebin/*.beam"),
	Pr = [F || F <- Ex, {ok, {_, [{attributes, A}]}} <- [beam_lib:chunks(F, [attributes])],
		lists:keymember(list_to_atom("__protocol__"), 1, A)],
	beam_lib:strip_files(Pr, ["Attr", "CInf", "Docs", "ExCk", "Dbgi"]),
	beam_lib:strip_files(Ex -- Pr, ["Attr", "CInf", "Docs", "ExCk"]),
	beam_lib:strip_files(filelib:wildcard("'"$S"'/**/*.beam") -- Ex, ["Attr", "CInf"]), halt().'
echo "$S"
