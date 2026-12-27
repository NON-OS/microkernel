#!/usr/bin/env bash
# Build the NONOS C library: musl 1.2.6 with its Linux system-call layer
# replaced by overlay/ (see README.md). Output: a sysroot with include/,
# lib/libc.a and the crt objects, plus the nonos-cc driver.
#
#   userland/nonos_musl/build.sh [out-dir [arch]]  (default target/nonos_musl, x86_64)
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/target/nonos_musl}"
# The target machine: x86_64 (the default) or aarch64.
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) MARCH="-march=x86-64" ;;
	aarch64) MARCH="-march=armv8-a -mbranch-protection=standard" ;;
	*) echo "nonos_musl: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
TRIPLE="$ARCH-unknown-linux-musl"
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
# fetch.sh asks the musl host, then the Alpine distfiles, each held to $SHA.
[ -f "$TARBALL" ] || bash "$HERE/fetch.sh" "$TARBALL" "$VER" "$SHA"
echo "$SHA  $TARBALL" | sha256sum -c --quiet -

rm -rf "$SRC"
mkdir -p "$SRC"
tar -xzf "$TARBALL" -C "$SRC" --strip-components=1
while read -r f; do
	case "$f" in ''|'#'*) continue ;; esac
	rm "$SRC/$f"
done < "$HERE/remove.list"
cp -R "$HERE/overlay/." "$SRC/"
patch -d "$SRC" -p1 -f -F 0 < "$HERE/strptime.patch"
patch -d "$SRC" -p1 -f -F 0 < "$HERE/thread-name.patch"
patch -d "$SRC" -p1 -f -F 0 < "$HERE/arc4random.patch"

# clang, as the flags below are clang (--target, -fuse-ld=lld). A shell
# CC, which `nix develop` sets to gcc, is not taken for it; MUSL_CC names
# another clang.
CC="${MUSL_CC:-clang}"
# The stack protector is on. musl builds the code that runs before the thread
# pointer exists without it (its NOSSP_SRCS), and src/nonos/sys.c entry
# point carries no canary for the same reason.
# -fstack-clash-protection probes a frame larger than a page as it grows, so
# no function steps over a thread stack one-page guard.
CFLAGS="--target=$TRIPLE -fPIC -O2 -fstack-protector-strong -fstack-clash-protection $MARCH"
( cd "$SRC" && CC="$CC" AR=llvm-ar RANLIB=llvm-ranlib CFLAGS="$CFLAGS" LDFLAGS="-fuse-ld=lld" ./configure \
	--prefix="$SYSROOT" --target="$TRIPLE" \
	--disable-shared --enable-static >"$OUT/configure.log" 2>&1 ) \
	|| { tail -n 30 "$OUT/configure.log" >&2; exit 1; }
make -C "$SRC" -j"$(nproc)" lib/libc.a lib/crt1.o lib/crti.o lib/crtn.o >"$OUT/make.log" 2>&1 \
	|| { tail -40 "$OUT/make.log"; exit 1; }
rm -rf "$SYSROOT"
make -C "$SRC" install-headers install-libs >"$OUT/install.log" 2>&1 \
	|| { tail -20 "$OUT/install.log"; exit 1; }

# The driver names the bash that built it: a Nix sandbox has no /usr/bin/env.
# compiler-rt builtins where the host clang has none for the target and the
# caller names none: built from the pinned Rust toolchain (rt/), and linked by
# nonos-cc when it finds no other.
if [ "$ARCH" = aarch64 ] && [ -z "${NONOS_RT:-}" ]; then
	CARGO_TARGET_DIR="$OUT/rt" cargo build --locked --release --manifest-path "$HERE/rt/Cargo.toml" \
		--target "$ROOT/userland/aarch64-nonos-user.json" -Zbuild-std=core,compiler_builtins \
		>"$OUT/rt.log" 2>&1 || { tail -20 "$OUT/rt.log"; exit 1; }
	cp "$OUT/rt/aarch64-nonos-user/release/libnonos_c_rt.a" "$SYSROOT/lib/libnonos_c_rt.a"
fi

bash "$HERE/dev_probe.sh" "$OUT" "$CC" "$CFLAGS"

sed -e "s|@SYSROOT@|$SYSROOT|g" -e "s|@TRIPLE@|$TRIPLE|g" -e "s|@MARCH@|$MARCH|g" \
	-e "1s|.*|#!$(command -v bash)|" "$HERE/nonos-cc.in" > "$OUT/nonos-cc"
chmod +x "$OUT/nonos-cc"
echo "nonos_musl: $SYSROOT ($(stat -c %s "$SYSROOT/lib/libc.a") bytes libc.a)"
