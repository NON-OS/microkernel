#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# One Swift file compiled as Embedded Swift into an object for NONOS:
#   bash userland/nonos_swift/swiftc.sh OUT.o FILE.swift [FRONTEND FLAGS]
# The pinned frontend (swift.sh) compiles the whole module in one job for
# x86_64-unknown-linux-gnu, the triple of the embedded standard library;
# the object is position independent and calls only functions of the C
# library (malloc, free, posix_memalign, putchar, memmove and the like), so
# nonos-cc links it with the NONOS C library like any C object, adding
# $SWIFT_TABLES where the program uses String. Nothing of the compiler goes
# into the object but the code of the standard library it specialises.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
[ $# -ge 2 ] || { echo "usage: swiftc.sh OUT.o FILE.swift [FRONTEND FLAGS]" >&2; exit 2; }
. "$HERE/swift.sh"
out="$1" src="$2"
shift 2
exec "$NONOS_SWIFT_FRONTEND" -frontend -c "$src" -o "$out" -target x86_64-unknown-linux-gnu \
	-resource-dir "$NONOS_SWIFT_RESOURCE" -enable-experimental-feature Embedded "$@"
