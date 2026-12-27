#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# libffi for the GHC runtime of NONOS, from the libffi tarball the release
# carries (libffi-tarballs/ of the pinned source), built with nonos-cc as a
# static library alone:
#   bash userland/nonos_haskell/libffi.sh TREE OUT MUSL [arch]
# The libffi hadrian would build includes <linux/limits.h> for its static
# trampolines, which map a file of code twice; the NONOS C library carries
# no kernel headers and NONOS maps no file, so it is built here without
# them (--disable-exec-static-tramp) and configure.args hands it to GHC
# (--with-system-libffi). The archive is refused if it traps into the
# kernel by itself. Prints OUT, which holds include/ and lib/libffi.a.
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
TREE="$1" MUSL="$3" ARCH="${4:-x86_64}"
mkdir -p "$2"
OUT="$(cd "$2" && pwd)"
TARBALLS=("$TREE"/libffi-tarballs/libffi-*.tar.gz)
[ ${#TARBALLS[@]} = 1 ] && [ -f "${TARBALLS[0]}" ] ||
	{ echo "nonos_haskell: $TREE/libffi-tarballs holds no one libffi tarball" >&2; exit 1; }
rm -rf "$OUT/src" "$OUT/include" "$OUT/lib"
mkdir -p "$OUT/src"
tar -xzf "${TARBALLS[0]}" -C "$OUT/src" --strip-components=1
(cd "$OUT/src" && ./configure --build=x86_64-pc-linux-gnu --host="$ARCH-unknown-linux-musl" \
	CC="$MUSL/nonos-cc" AR="$(command -v llvm-ar)" RANLIB="$(command -v llvm-ranlib)" \
	NM="$(command -v llvm-nm)" --prefix="$OUT" --disable-shared --enable-static --with-pic \
	--disable-exec-static-tramp --disable-docs --disable-multi-os-directory &&
	make -j"${JOBS:-2}" && make install) > "$OUT/build.log" 2>&1 ||
	{ tail -n 30 "$OUT/build.log" >&2; config_log "$OUT/src"; echo "nonos_haskell: libffi did not build" >&2; exit 1; }
rm -rf "$OUT/src"
bash "$ROOT/tools/nonos-native-check" objects "$ARCH" "$OUT/lib/libffi.a" > "$OUT/native"
echo "$OUT"
