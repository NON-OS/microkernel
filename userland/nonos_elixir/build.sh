#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Elixir for NONOS, compiled on the build machine:
#   userland/nonos_elixir/build.sh [OUT]
# The pinned release (tools/nonos_elixir, fetched into NONOS_SRC_CACHE,
# default target/src-cache, and refused unless its sha256 is the pinned
# one) is copied to OUT/elixir (default target/nonos_elixir) and compiled
# there by `make compile` of the release, with the erl, erlc and escript of
# userland/nonos_erlang/host.sh (HOST, default target/erlang-host) first in
# PATH. The beam files are machine independent: the same files run on the
# BEAM of NONOS (userland/nonos_erlang/build.sh) and on the BEAM of the build
# machine. Two things of the release are given from here: yecc, which
# compiles the parser of Elixir, compiled from lib/parsetools of the OTP
# tree of host.sh (whose build makes kernel, stdlib, compiler and tools
# alone) into OUT/yecc; and generate_app.escript, whose #! line names
# /usr/bin/env, which a Nix build has not, copied to OUT/generate_app with
# a #! line that names the escript of host.sh. Built once for a release,
# this script and that Erlang. Prints OUT/elixir.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "${1:-$ROOT/target/nonos_elixir}"
OUT="$(cd "${1:-$ROOT/target/nonos_elixir}" && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
fail() { echo "nonos_elixir build: $*" >&2; exit 1; }
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_elixir "$ROOT/target/elixir" --cache "$CACHE")"
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "${HOST:-$ROOT/target/erlang-host}")"
E="$OUT/elixir"
STAMP="$(cat "$PRISTINE/.nonos-unpacked" "$HERE/build.sh" "$HB/.nonos-built" | sha256sum)"
if [ "$(cat "$E/.nonos-built" 2>/dev/null)" != "$STAMP" ]; then
	rm -rf "$E" "$OUT/yecc" "$OUT/generate_app"
	cp -Rp "$PRISTINE" "$E"
	mkdir -p "$OUT/yecc/parsetools/ebin"
	cp -R "$HB/lib/parsetools/include" "$OUT/yecc/parsetools/"
	"$HB/bin/erlc" -I "$HB/lib/stdlib/include" -o "$OUT/yecc/parsetools/ebin" \
		"$HB/lib/parsetools/src/yecc.erl" "$HB/lib/parsetools/src/yeccparser.erl" \
		"$HB/lib/parsetools/src/yeccscan.erl" || fail "yecc does not compile"
	{ echo "#!$HB/bin/escript"; tail -n +2 "$E/lib/elixir/scripts/generate_app.escript"; } > "$OUT/generate_app"
	chmod 0755 "$OUT/generate_app"
	(cd "$E" && PATH="$HB/bin:$PATH" ERL_LIBS="$OUT/yecc" make compile GENERATE_APP="$OUT/generate_app") \
		> "$OUT/make.log" 2>&1 || { tail -n 30 "$OUT/make.log" >&2; fail "make compile failed"; }
	for app in elixir eex ex_unit logger; do
		[ -f "$E/lib/$app/ebin/$app.app" ] || fail "no $app.app: the release did not compile"
	done
	echo "$STAMP" > "$E/.nonos-built"
fi
echo "$E"
