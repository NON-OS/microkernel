#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The configured tree of the GHC cross compiler for NONOS, which build.sh
# builds from:
#   bash userland/nonos_haskell/prepare.sh OUT [arch]
# The pinned archives come from python3 -m nonos_haskell (tools/, the cache
# NONOS_SRC_CACHE). OUT/boot is the pinned static GHC of the build machine,
# unpacked once and made to run in place (the configure of its bindist and
# its settings file) with clang as its C compiler: hadrian gives the C
# compiler of the build machine the --target flag GCC does not take.
# OUT/build a fresh copy of the release with its
# testsuite, where hadrian is built from the pinned bootstrap sources by the
# boot compiler, and configure is run for the target ARCH-unknown-linux-musl
# with nonos-cc of NONOS_MUSL as its C compiler, the LLVM ar, nm, ranlib,
# objdump and ld.lld as its tools, GNU ld (NONOS_MERGE_LD, else ld.bfd) as
# the command that merges objects (ld -r), the libffi of libffi.sh
# (OUT/libffi) and the arguments of configure.args.
# Prints OUT/build.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	*) echo "nonos_haskell: no port for $ARCH (x86_64)" >&2; exit 2 ;;
esac
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
[ -x "$MUSL/nonos-cc" ] || { echo "nonos_haskell: $MUSL/nonos-cc missing: build userland/nonos_musl first" >&2; exit 1; }
MUSL="$(cd "$MUSL" && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
pinned() { (cd "$ROOT/tools" && python3 -m nonos_haskell "$ROOT/target/haskell" --cache "$CACHE" "$@"); }
step() { # LOG COMMAND...
	local log="$1"; shift
	"$@" > "$log" 2>&1 || { echo "nonos_haskell: failed: $*" >&2; tail -n 40 "$log" >&2; case " $* " in *configure*) config_log . ;; esac; exit 1; }
}

# What autoconf tried last before it stopped: the newest config.log under DIR,
# up to the dump of its variables, which closes it and says nothing of why.
config_log() { # DIR
	local f
	f="$(find "$1" -maxdepth 3 -name config.log -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
	[ -n "$f" ] || return 0
	echo "--- $f" >&2
	sed -n '/^## Cache variables/q;p' "$f" | tail -n 40 >&2
}
tool() { command -v "$1" || { echo "nonos_haskell: $1 is not on PATH" >&2; exit 1; }; }
# The C compiler of the build machine, which links its programs: NONOS_HOST_CC,
# else clang (a Nix build gives the wrapped clang, as its clang links nothing).
HOST_CC="${NONOS_HOST_CC:-$(tool clang)}"
# GHC merges the object of a module with its foreign stubs by this command.
# Named, never taken from LD: ld.lld 21 -r writes section symbols on no
# section (sections.sh), and the ld first on the PATH of a Nix build is not
# the one of a build outside it.
MERGE="${NONOS_MERGE_LD:-$(tool ld.bfd)}"
case "$("$MERGE" --version 2>/dev/null)" in
	"GNU ld"*) ;;
	*) echo "nonos_haskell: $MERGE is not GNU ld: it merges the objects of the target" >&2; exit 1 ;;
esac
TREE="$(pinned)"
BOOTTAR="$(pinned --archive boot)"
SOURCES="$(pinned --archive hadrian)"

# The boot compiler: its profiled libraries and documents are not needed to
# build hadrian or the stage 1 compiler.
BOOT="$OUT/boot"
STAMP="$(sha256sum "$BOOTTAR" "$HERE/prepare.sh" | sha256sum)"
if [ "$(cat "$BOOT/.nonos-ready" 2>/dev/null)" != "$STAMP" ]; then
	rm -rf "$BOOT"
	mkdir -p "$BOOT"
	tar -xJf "$BOOTTAR" -C "$BOOT" --strip-components=1 \
		--exclude='*.p_hi' --exclude='*_p.a' --exclude='*.p_o' --exclude='*/doc/*'
	(cd "$BOOT" && step "$OUT/boot-configure.log" ./configure --prefix="$BOOT/unused" CC="$HOST_CC" &&
		step "$OUT/boot-settings.log" make lib/settings)
	echo "$STAMP" > "$BOOT/.nonos-ready"
fi
GHC="$BOOT/bin/ghc"
"$GHC" --numeric-version > /dev/null

B="$OUT/build"
rm -rf "$B"
cp -Rp "$TREE" "$B"
(cd "$B/hadrian/bootstrap" &&
	step "$OUT/hadrian.log" python3 bootstrap.py -w "$GHC" -s "$SOURCES" --no-archive)
FFI="$(bash "$HERE/libffi.sh" "$TREE" "$OUT/libffi" "$MUSL" "$ARCH")"
mapfile -t args < <(grep -v '^#' "$HERE/configure.args")
(cd "$B" && step "$OUT/configure.log" ./configure --build=x86_64-unknown-linux \
	--host=x86_64-unknown-linux --target="$ARCH-unknown-linux-musl" GHC="$GHC" \
	CC_STAGE0="$HOST_CC" LD_STAGE0=ld AR_STAGE0=ar CC="$MUSL/nonos-cc" CXX="$MUSL/nonos-cc" \
	LD="$(tool ld.lld)" AR="$(tool llvm-ar)" NM="$(tool llvm-nm)" RANLIB="$(tool llvm-ranlib)" \
	OBJDUMP="$(tool llvm-objdump)" MergeObjsCmd="$MERGE" --with-system-libffi --with-ffi-includes="$FFI/include" \
	--with-ffi-libraries="$FFI/lib" "${args[@]}")
# GHC names the target x86_64-unknown-linux, without the musl of the triple,
# in the --target it gives the C compiler after the one of nonos-cc: the
# triple of NONOS is put back, so clang compiles for the target nonos-cc
# names and not for a Linux of glibc.
sed -i "s/--target=$ARCH-unknown-linux\"/--target=$ARCH-unknown-linux-musl\"/g" "$B/hadrian/cfg/default.target"
grep -q "\"--target=$ARCH-unknown-linux-musl\"" "$B/hadrian/cfg/default.target" ||
	{ echo "nonos_haskell: the target of configure names no C compiler of $ARCH-unknown-linux-musl" >&2; exit 1; }
mkdir -p "$B/_build"
cp "$HERE/hadrian.settings" "$B/_build/hadrian.settings"
echo "$B"
