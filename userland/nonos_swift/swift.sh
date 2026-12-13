# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Sourced by swiftc.sh and suite/build.sh: the Swift compiler of the build
# is $NONOS_SWIFT_FRONTEND alone, never one found on PATH, its embedded
# standard library the resource directory $NONOS_SWIFT_RESOURCE, and the
# tests the Swift source $NONOS_SWIFT_SRC, all three of one release: the
# swiftPackages of the nixpkgs of flake.lock (tools/nix/shell.nix). Sets
# SWIFT_VERSION and SWIFT_TABLES, the archive of the Unicode data tables.
[ -n "${NONOS_SWIFT_FRONTEND:-}" ] && [ -x "$NONOS_SWIFT_FRONTEND" ] ||
	{ echo "nonos_swift: NONOS_SWIFT_FRONTEND must name the swift-frontend of the development shell" >&2; exit 1; }
[ -n "${NONOS_SWIFT_RESOURCE:-}" ] && [ -d "$NONOS_SWIFT_RESOURCE/embedded/Swift.swiftmodule" ] ||
	{ echo "nonos_swift: NONOS_SWIFT_RESOURCE must name the lib/swift of the embedded standard library" >&2; exit 1; }
[ -n "${NONOS_SWIFT_SRC:-}" ] && [ -f "$NONOS_SWIFT_SRC/cmake/SwiftVersion.cmake" ] ||
	{ echo "nonos_swift: NONOS_SWIFT_SRC must name the Swift source of the shell" >&2; exit 1; }
SWIFT_VERSION="$("$NONOS_SWIFT_FRONTEND" --version 2>&1 | sed -n 's/^Swift version \([0-9.]*\) .*/\1/p')"
src_version="$(sed -n 's/^set(SWIFT_VERSION_\(MAJOR\|MINOR\|PATCHLEVEL\) \([0-9]*\)).*/\2/p' \
	"$NONOS_SWIFT_SRC/cmake/SwiftVersion.cmake" | paste -sd.)"
[ -n "$SWIFT_VERSION" ] && [ "$SWIFT_VERSION" = "$src_version" ] ||
	{ echo "nonos_swift: swift-frontend ${SWIFT_VERSION:-of no version} and the source $src_version differ" >&2; exit 1; }
[ "$SWIFT_VERSION" = 6.2.4 ] ||
	{ echo "nonos_swift: Swift $SWIFT_VERSION is not the pinned 6.2.4" >&2; exit 1; }
SWIFT_TABLES="$NONOS_SWIFT_RESOURCE/embedded/x86_64-unknown-linux-gnu/libswiftUnicodeDataTables.a"
[ -f "$SWIFT_TABLES" ] || { echo "nonos_swift: no Unicode data tables at $SWIFT_TABLES" >&2; exit 1; }
