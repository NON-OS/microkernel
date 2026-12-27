#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# libffi for the Zero VM: the pinned release (tools/nonos_java/pins.py, the
# one userland/nonos_cpython/build.sh pins) compiled by nonos-cc as a static
# library, installed under OUT (include/ffi.h, lib/libffi.a), the prefix
# configure.args gives OpenJDK as --with-libffi.
#   userland/nonos_java/libffi.sh OUT [NONOS_MUSL [CACHE]]
# Zero calls every native method through ffi_call (cpu/zero/interpreterRT_zero.cpp).
# The static trampolines of libffi are left out: they map their code page
# from the file of the library through /proc/self/maps, and NONOS maps no
# file and has no /proc. No closure is made: Zero makes none, and the
# fallback linker, whose upcalls would, is not built (configure.args).
# Every member of lib/libffi.a is checked not to trap into the kernel by
# itself (tools/nonos-native-check objects). Built once: a second run finds
# lib/libffi.a and checks it again.
set -euo pipefail

# What autoconf tried last before it stopped: the newest config.log under DIR,
# up to the dump of its variables, which closes it and says nothing of why.
config_log() { # DIR
	local f
	f="$(find "$1" -maxdepth 3 -name config.log -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
	[ -n "$f" ] || return 0
	echo "--- $f" >&2
	sed -n '/^## Cache variables/q;p' "$f" | tail -n 40 >&2
}
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
[ $# -ge 1 ] || { echo "usage: libffi.sh OUT [NONOS_MUSL [CACHE]]" >&2; exit 2; }
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
MUSL="$(cd "${2:-${NONOS_MUSL:-$ROOT/target/nonos_musl}}" && pwd)"
CACHE="${3:-${NONOS_SRC_CACHE:-$ROOT/target/src-cache}}"
[ -x "$MUSL/nonos-cc" ] || { echo "libffi.sh: no $MUSL/nonos-cc: build userland/nonos_musl first" >&2; exit 1; }
if [ ! -f "$OUT/lib/libffi.a" ]; then
	SRC="$(cd "$ROOT/tools" && python3 -m nonos_java libffi "$OUT/src" --cache "$CACHE")"
	rm -rf "$OUT/obj"
	mkdir -p "$OUT/obj"
	( cd "$OUT/obj" && "$SRC/configure" --host=x86_64-unknown-linux-musl --prefix="$OUT" \
		CC="$MUSL/nonos-cc" AR=llvm-ar RANLIB=llvm-ranlib LD=ld.lld NM=llvm-nm \
		--disable-shared --enable-static --disable-docs --disable-multi-os-directory \
		--disable-exec-static-tramp > "$OUT/configure.log" 2>&1 &&
		make -j2 > "$OUT/make.log" 2>&1 && make install > "$OUT/install.log" 2>&1 ) ||
		{ tail -30 "$OUT"/*.log >&2; config_log "$OUT/obj"; echo "libffi.sh: the build failed" >&2; exit 1; }
fi
[ -f "$OUT/include/ffi.h" ] || { echo "libffi.sh: no $OUT/include/ffi.h" >&2; exit 1; }
bash "$ROOT/tools/nonos-native-check" objects x86_64 "$OUT/lib/libffi.a" > "$OUT/check.log" ||
	{ cat "$OUT/check.log" >&2; echo "libffi.sh: a member of libffi.a traps by itself" >&2; exit 1; }
echo "libffi.sh: $OUT/lib/libffi.a, $(llvm-ar t "$OUT/lib/libffi.a" | wc -l) members, none traps"
