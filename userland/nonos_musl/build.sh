#!/usr/bin/env bash
# Build the NONOS C library: musl 1.2.6 with its Linux system-call layer
# replaced by overlay/ (see README.md). Output: a sysroot with include/,
# lib/libc.a and the crt objects, plus the nonos-cc driver.
#
#   userland/nonos_musl/build.sh [out-dir]     (default target/nonos_musl)
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/target/nonos_musl}"
# The release tarball, whose detached signature (musl-$VER.tar.gz.asc) verifies
# against the signing key of musl, fingerprint 8364 8929 0BB6 B70F 99FF DA05 56BC
# DB59 3020 450F; the sha256 is pinned here, and is the same nixpkgs pins.
VER=1.2.6
SHA=d585fd3b613c66151fc3249e8ed44f77020cb5e6c1e635a616d3f9f82460512a

mkdir -p "$OUT"
# Absolute from here on: configure runs inside $SRC, where a relative $OUT
# (make passes target/nonos_musl) names nothing.
OUT="$(cd "$OUT" && pwd)"
TARBALL="${MUSL_TARBALL:-$OUT/musl-$VER.tar.gz}"
SRC="$OUT/src"
SYSROOT="$OUT/sysroot"
if [ ! -f "$TARBALL" ]; then
	curl -fsSL -o "$TARBALL.part" "https://musl.libc.org/releases/musl-$VER.tar.gz"
	mv "$TARBALL.part" "$TARBALL"
fi
echo "$SHA  $TARBALL" | sha256sum -c --quiet -

rm -rf "$SRC"
mkdir -p "$SRC"
tar -xzf "$TARBALL" -C "$SRC" --strip-components=1
while read -r f; do
	case "$f" in ''|'#'*) continue ;; esac
	rm "$SRC/$f"
done < "$HERE/remove.list"
cp -R "$HERE/overlay/." "$SRC/"

# clang only: the flags below (--target, lld, llvm-ar) are those of clang. CC is not
# read, so a shell that sets CC=gcc for other builds does not break this one;
# MUSL_CC names another clang if needed.
CC="${MUSL_CC:-clang}"
# The stack protector is on. musl builds the code that runs before the thread
# pointer exists without it (its NOSSP_SRCS), and src/nonos/sys.c entry
# point carries no canary for the same reason.
# -fstack-clash-protection probes a frame larger than a page as it grows, so
# no function steps over a thread stack one-page guard.
CFLAGS="--target=x86_64-unknown-linux-musl -fPIC -O2 -fstack-protector-strong -fstack-clash-protection -march=x86-64"
( cd "$SRC" && CC="$CC" AR=llvm-ar RANLIB=llvm-ranlib CFLAGS="$CFLAGS" LDFLAGS="-fuse-ld=lld" ./configure \
	--prefix="$SYSROOT" --target=x86_64-unknown-linux-musl \
	--disable-shared --enable-static >"$OUT/configure.log" 2>&1 )
make -C "$SRC" -j"$(nproc)" lib/libc.a lib/crt1.o lib/crti.o lib/crtn.o >"$OUT/make.log" 2>&1 \
	|| { tail -40 "$OUT/make.log"; exit 1; }
rm -rf "$SYSROOT"
make -C "$SRC" install-headers install-libs >"$OUT/install.log" 2>&1 \
	|| { tail -20 "$OUT/install.log"; exit 1; }

# The driver names the bash that built it: a Nix sandbox has no /usr/bin/env.
sed -e "s|@SYSROOT@|$SYSROOT|g" -e "1s|.*|#!$(command -v bash)|" "$HERE/nonos-cc.in" > "$OUT/nonos-cc"
chmod +x "$OUT/nonos-cc"
echo "nonos_musl: $SYSROOT ($(stat -c %s "$SYSROOT/lib/libc.a") bytes libc.a)"
