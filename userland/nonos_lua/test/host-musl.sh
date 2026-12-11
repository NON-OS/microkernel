#!/usr/bin/env bash
# The stock C library the NONOS one is made from, for this Linux host:
#   userland/nonos_lua/test/host-musl.sh OUT
# musl of the version and sha256 userland/nonos_musl/build.sh pins, built
# with nothing of the NONOS overlay, and OUT/host-cc, which compiles and
# links a static program against it. A program built with it makes the
# Linux calls that C library makes, which is what the call probe
# (probe.sh) reads; the reference run of the suite uses it as well.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$1"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
BUILD="$ROOT/userland/nonos_musl/build.sh"
VER="$(sed -n 's/^VER=//p' "$BUILD")"
SHA="$(sed -n 's/^SHA=//p' "$BUILD")"
[ -n "$VER" ] && [ -n "$SHA" ] || { echo "nonos_lua: no musl pin in $BUILD" >&2; exit 1; }
[ "$(uname -m)" = x86_64 ] || { echo "nonos_lua: the host C library is built on x86_64 alone" >&2; exit 2; }
if [ ! -x "$OUT/host-cc" ]; then
	TARBALL="${MUSL_TARBALL:-$OUT/musl-$VER.tar.gz}"
	[ -f "$TARBALL" ] || bash "$ROOT/userland/nonos_musl/fetch.sh" "$TARBALL" "$VER" "$SHA"
	echo "$SHA  $TARBALL" | sha256sum -c --quiet -
	rm -rf "$OUT/src" "$OUT/sysroot"
	mkdir -p "$OUT/src"
	tar -xzf "$TARBALL" -C "$OUT/src" --strip-components=1
	( cd "$OUT/src" && CC="${MUSL_CC:-clang}" AR=llvm-ar RANLIB=llvm-ranlib CFLAGS="-O2" \
		./configure --prefix="$OUT/sysroot" --disable-shared --enable-static > "$OUT/configure.log" 2>&1 )
	make -C "$OUT/src" -j"${JOBS:-2}" install-headers install-libs > "$OUT/make.log" 2>&1 ||
		{ tail -20 "$OUT/make.log" >&2; exit 1; }
	# Written last: its presence says the library is whole.
	cat > "$OUT/host-cc" <<EOF
#!$(command -v bash)
set -euo pipefail
S="$OUT/sysroot"
common=(-nostdinc -isystem "\$S/include" -isystem "\$(clang -print-resource-dir)/include")
for a in "\$@"; do case "\$a" in -c) exec clang "\${common[@]}" "\$@" ;; esac; done
exec clang "\${common[@]}" -nostdlib -static -fuse-ld=lld "\$S/lib/crt1.o" "\$S/lib/crti.o" "\$@" "\$S/lib/libc.a" "\$S/lib/crtn.o"
EOF
	chmod +x "$OUT/host-cc"
fi
echo "$OUT/host-cc"
