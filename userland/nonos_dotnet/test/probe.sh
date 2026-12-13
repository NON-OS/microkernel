#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The call probe of nonos_lua (userland/nonos_lua/test/probe.sh) over the
# Linux link of dotnet-hello that hello.sh wrote: which calls the program
# asks of the C library that the NONOS C library has no case for
# (OUT/probe/unanswered) or refuses (OUT/probe/refused), and its output and
# exit code under those answers, with the clone and mprotect rules of
# userland/nonos_lua/test/rules_library.h. A prediction of a booted run,
# never the evidence of one; the gaps it finds are listed in README.md.
#   bash userland/nonos_dotnet/test/probe.sh [OUT]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_dotnet}" && pwd)"
PROGRAM="$OUT/hello/dotnet-hello-linux"
[ -x "$PROGRAM" ] || { echo "nonos_dotnet probe: no $PROGRAM; run test/hello.sh first" >&2; exit 1; }
mkdir -p "$OUT/probe"
code=0
NONOS_PROBE_LIBRARY=1 bash "$ROOT/userland/nonos_lua/test/probe.sh" "$OUT/probe" "$PROGRAM" > "$OUT/probe/out" 2> "$OUT/probe/err" || code=$?
echo "nonos_dotnet probe: exit code $code, $(wc -l < "$OUT/probe/out") lines of output"
echo "unanswered:" && cat "$OUT/probe/unanswered"
echo "refused:" && cat "$OUT/probe/refused"
