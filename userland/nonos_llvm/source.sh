#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The pinned LLVM tree both builds read (toolchain.sh and build.sh): the
# tarball held to its sha256 (tools/nonos_llvm/pins.py) and unpacked without
# its tests, then the driver patch, once per unpacked tree. Prints the tree.
#
#   userland/nonos_llvm/source.sh CACHE OUT
# CACHE is where the pinned files are fetched, OUT the out directory of the
# build the tree is unpacked under.
set -euo pipefail
[ $# -eq 2 ] || { echo "usage: source.sh CACHE OUT" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
SRC="$(cd "$ROOT/tools" && python3 -m nonos_llvm llvm "$1" "$2")"
if [ ! -f "$SRC/.nonos-patched" ]; then
	for p in "$HERE"/patches/*.patch; do patch -d "$SRC" -p1 -f -F 0 < "$p" > /dev/null; done
	touch "$SRC/.nonos-patched"
fi
echo "$SRC"
