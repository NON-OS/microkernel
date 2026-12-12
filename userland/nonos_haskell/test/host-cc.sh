#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The C compiler that links GHC objects of NONOS with the stock musl the
# NONOS C library is made from, for a run on this host:
#   bash userland/nonos_haskell/test/host-cc.sh DIR
# host-cc of userland/nonos_lua/test/host-musl.sh (built once under
# NONOS_HASKELL_HOST, default target/nonos_haskell-host), wrapped as DIR/cc
# so that the -lm, -lrt, -ldl and -lpthread the runtime links are found in
# that musl and never in the C library of this host. The response file
# GHC passes is read into arguments first, as host-cc looks for -c among
# them. Prints DIR/cc. The program is static at a fixed address: the
# objects are PIC, the link is not a PIE, which host-cc does not make.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
mkdir -p "$1"
DIR="$(cd "$1" && pwd)"
# The 128-bit division the runtime calls (__udivti3) is in the compiler
# runtime, which host-cc does not link: NONOS_RT names it, as for nonos-cc,
# else the one clang links by default.
RT="${NONOS_RT:-$(clang -print-libgcc-file-name)}"
[ -f "$RT" ] || { echo "nonos_haskell: no compiler runtime at $RT: set NONOS_RT" >&2; exit 1; }
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_HASKELL_HOST:-$ROOT/target/nonos_haskell-host}/musl")"
cat > "$DIR/cc" <<CC
#!$(command -v bash)
# A response file of GHC holds one argument a line, in double quotes,
# each backslash escaping the character after it.
args=()
for a in "\$@"; do
	if [ "\${a#@}" != "\$a" ] && [ -f "\${a#@}" ]; then
		while IFS= read -r line; do args+=("\$(sed 's/^"//; s/"\$//; s/\\\\\(.\)/\\1/g' <<< "\$line")"); done < "\${a#@}"
	else
		args+=("\$a")
	fi
done
for a in "\${args[@]}"; do [ "\$a" != -c ] || exec "$HCC" "\${args[@]}"; done
exec "$HCC" -L"$(dirname "$HCC")/sysroot/lib" "\${args[@]}" "$RT"
CC
chmod +x "$DIR/cc"
echo "$DIR/cc"
