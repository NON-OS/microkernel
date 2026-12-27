#!/usr/bin/env bash
# Build CRuby for NONOS against the NONOS C library (userland/nonos_musl):
# a static miniruby and a static ruby with its extension libraries and
# encodings linked in, since NONOS has no dynamic loader (see README.md).
#   userland/nonos_ruby/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_ruby) or aarch64
# (target/nonos_ruby-aarch64). The NONOS C library for the same machine
# comes first: NONOS_MUSL (default target/nonos_musl, or
# target/nonos_musl-aarch64), as userland/nonos_musl/build.sh makes it.
# Cross-compiling CRuby needs a ruby of the same release on the build
# machine: HOST_RUBY names one, else it is built here from the same pinned
# source, once, under target/ruby/host (no ruby of the distribution
# of the build machine is used).
# Output: OUT/bin/ruby and OUT/bin/miniruby, stripped; OUT/install, what
# `make install` lays out under /usr; OUT/build, the build tree, with the
# link line and the linker map of each program beside it; OUT/nonos-ruby-cc.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
# The trap each machine makes, which nonos-ruby-cc refuses in an object, and
# a disassembler that reads that machine (binutils on x86_64 reads only x86).
case "$ARCH" in
	x86_64) SUFFIX="" TRAP=syscall DIS=objdump ;;
	aarch64) SUFFIX="-aarch64" TRAP=svc DIS=llvm-objdump ;;
	*) echo "nonos_ruby: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_ruby$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
JOBS="${JOBS:-2}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
MUSL="$(cd "$MUSL" && pwd)"
for f in "$MUSL/sysroot/lib/libc.a" "$MUSL/nonos-cc"; do
	[ -e "$f" ] || { echo "nonos_ruby: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done

# Runs a step with its output in LOG, and on failure shows the end of it.
step() { # LOG COMMAND...
	local log="$1"; shift
	if ! "$@" > "$log" 2>&1; then
		echo "nonos_ruby: failed: $*" >&2
		tail -n 40 "$log" >&2
		case " $* " in *configure*) config_log . ;; esac
		exit 1
	fi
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

# The pinned release, its sha256 checked (tools/nonos_ruby), unpacked once.
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_ruby "$ROOT/target/ruby" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"

# The ruby of the build machine, the same release, from the unpatched tree.
HOSTRUBY="${HOST_RUBY:-$(dirname "$PRISTINE")/host/inst/bin/ruby}"
if [ ! -x "$HOSTRUBY" ]; then
	H="$(dirname "$PRISTINE")/host"
	mkdir -p "$H"
	cd "$H"
	step configure.log "$PRISTINE/configure" --prefix="$H/inst" --with-baseruby=no \
		--disable-install-doc --disable-yjit --disable-zjit \
		--with-out-ext=openssl,psych,fiddle,readline,pty,syslog
	step make.log make -j"$JOBS"
	step install.log make install
fi

# The tree NONOS builds: a copy, patched with no fuzz, so a release whose
# file moved under a patch stops the build. Each patch says why. The copy
# is made again when the release or a patch is not the one it was made from.
SRC="$OUT/src"
PATCHED="$(cat "$PRISTINE/.nonos-unpacked" "$HERE"/patches/*.patch | sha256sum)"
if [ "$(cat "$SRC/.nonos-patched" 2>/dev/null)" != "$PATCHED" ]; then
	rm -rf "$SRC" "$SRC.part"
	cp -Rp "$PRISTINE" "$SRC.part"
	for p in "$HERE"/patches/*.patch; do
		patch -d "$SRC.part" -p1 -f -F 0 < "$p" >/dev/null
	done
	echo "$PATCHED" > "$SRC.part/.nonos-patched"
	mv "$SRC.part" "$SRC"
fi

sed -e "s|@BASH@|$(command -v bash)|g" -e "s|@CC@|$MUSL/nonos-cc|g" \
	-e "s|@SYSROOT@|$MUSL/sysroot|g" \
	-e "s|@TRAP@|$TRAP|g" -e "s|@OBJDUMP@|$DIS|g" "$HERE/nonos-ruby-cc.in" > "$OUT/nonos-ruby-cc"
chmod +x "$OUT/nonos-ruby-cc"

# CRuby for NONOS. Every tool is named: configure would otherwise look for
# the prefixed ones of the host triple. The extension libraries are those that
# need no library outside the tree and no fork (ext.list), linked in.
B="$OUT/build"
rm -rf "$B" "$OUT/install" "$OUT/bin"
mkdir -p "$B" "$OUT/bin"
cd "$B"
EXTS="$(grep -v '^#' "$HERE/ext.list" | paste -sd, -)"
# The json extension probes the CPU at run time with __builtin_cpu_supports,
# which links __cpu_model from compiler-rt; the builtins archive of NONOS
# leaves cpu_model out (linuxBuiltins in tools/nix/capsules.nix), so json is
# built without its SIMD scanners, which change its speed and not its output.
export JSON_DISABLE_SIMD=1
step configure.log env CONFIG_SITE="$HERE/config.site" "$SRC/configure" \
	--host="$ARCH-unknown-linux-musl" --build="$("$SRC/tool/config.guess")" \
	--with-baseruby="$HOSTRUBY" --prefix=/usr --disable-shared --with-static-linked-ext \
	--disable-dln --with-ext="$EXTS" --disable-install-doc --disable-yjit --disable-zjit \
	--without-gmp cppflags=-D__NONOS__ debugflags= \
	CC="$OUT/nonos-ruby-cc" AR=llvm-ar RANLIB=llvm-ranlib NM=llvm-nm STRIP=llvm-strip \
	OBJDUMP=llvm-objdump OBJCOPY=llvm-objcopy LD=ld.lld
step make.log make -j"$JOBS"
step miniruby.log make -j"$JOBS" miniruby
step install.log make install DESTDIR="$OUT/install"
llvm-strip -o "$OUT/bin/ruby" "$B/ruby"
llvm-strip -o "$OUT/bin/miniruby" "$B/miniruby"
echo "nonos_ruby: $OUT/bin/ruby, $OUT/bin/miniruby for $ARCH, CRuby $(basename "$PRISTINE"), C library $MUSL/sysroot"
