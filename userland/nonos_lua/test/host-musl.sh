#!/usr/bin/env bash
# The stock C library the NONOS one is made from, for this Linux host:
#   userland/nonos_lua/test/host-musl.sh OUT
# musl of the version and sha256 userland/nonos_musl/build.sh pins, built
# with nothing of the NONOS overlay, and OUT/host-cc, which compiles and
# links a static program against it and against no C library of this host.
# A program built with it makes the Linux calls that C library makes, which
# is what the call probe (probe.sh) reads; the reference run of the suite
# uses it as well.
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
# The library is whole once sysroot/.whole is there (a host-cc written before
# that marker existed says the same); host-cc itself is written anew each time.
if [ ! -f "$OUT/sysroot/.whole" ] && [ ! -x "$OUT/host-cc" ]; then
	TARBALL="${MUSL_TARBALL:-$OUT/musl-$VER.tar.gz}"
	[ -f "$TARBALL" ] || bash "$ROOT/userland/nonos_musl/fetch.sh" "$TARBALL" "$VER" "$SHA"
	echo "$SHA  $TARBALL" | sha256sum -c --quiet -
	rm -rf "$OUT/src" "$OUT/sysroot"
	mkdir -p "$OUT/src"
	tar -xzf "$TARBALL" -C "$OUT/src" --strip-components=1
	( cd "$OUT/src" && CC="${MUSL_CC:-clang}" AR=llvm-ar RANLIB=llvm-ranlib CFLAGS="-O2" \
		./configure --prefix="$OUT/sysroot" --disable-shared --enable-static > "$OUT/configure.log" 2>&1 ) ||
		{ tail -n 30 "$OUT/configure.log" >&2; exit 1; }
	make -C "$OUT/src" -j"${JOBS:-2}" install-headers install-libs > "$OUT/make.log" 2>&1 ||
		{ tail -20 "$OUT/make.log" >&2; exit 1; }
	: > "$OUT/sysroot/.whole"
fi
# A link finds every library a -l names itself: in the sysroot first, then in
# the directories the caller gave with -L, and never in a directory of the
# host (the search path of clang, LIBRARY_PATH, the -L flags a Nix compiler
# wrapper adds), where -lm once found the libm of glibc. A library found in
# none of them fails the link, as does a -l passed past it in -Wl or -Xlinker.
{ echo "#!$(command -v bash)"; printf 'S=%q\n' "$OUT/sysroot"; cat <<'CC'
set -euo pipefail
common=(-nostdinc -isystem "$S/include" -isystem "$(clang -print-resource-dir)/include")
for a in "$@"; do case "$a" in -c) exec clang "${common[@]}" "$@" ;; esac; done
dirs=("$S/lib") args=() want=""
for a in "$@"; do
	if [ "$want" = L ]; then dirs+=("$a"); want=""; continue; fi
	case "$a" in -L) want=L ;; -L*) dirs+=("${a#-L}") ;; esac
done
lib() {
	local d f="lib$1.a"
	case "$1" in :*) f="${1#:}" ;; esac
	for d in "${dirs[@]}"; do [ -f "$d/$f" ] && { args+=("$d/$f"); return; }; done
	echo "host-cc: $f is in neither $S/lib nor a -L directory; no library of the host is linked" >&2
	exit 1
}
linker() {
	local w ws
	IFS=, read -ra ws <<< "$1"
	for w in "${ws[@]}"; do case "$w" in -l*|--library*) echo "host-cc: pass $w to host-cc as -l, not to the linker" >&2; exit 1 ;; esac; done
}
for a in "$@"; do
	case "$want" in
	L) want=""; continue ;;
	l) want=""; lib "$a"; continue ;;
	X) want=""; linker "$a"; args+=("$a"); continue ;;
	esac
	case "$a" in
	-L) want=L ;;
	-L*) ;;
	-l) want=l ;;
	-l*) lib "${a#-l}" ;;
	-Xlinker) want=X; args+=("$a") ;;
	-Wl,*) linker "${a#-Wl,}"; args+=("$a") ;;
	*) args+=("$a") ;;
	esac
done
exec clang "${common[@]}" -nostdlib -static -fuse-ld=lld -Wl,-nostdlib \
	"$S/lib/crt1.o" "$S/lib/crti.o" "${args[@]}" "$S/lib/libc.a" "$S/lib/crtn.o"
CC
} > "$OUT/host-cc.new"
chmod +x "$OUT/host-cc.new"
mv -f "$OUT/host-cc.new" "$OUT/host-cc"
echo "$OUT/host-cc"
