#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The six libraries R links, static, from the patched trees of
# tools/nonos_r: zlib, xz, bzip2, pcre2 (no JIT), OpenSSL and curl.
#   bash userland/nonos_r/libs.sh SRC OUT KIND
# SRC is the directory python3 -m nonos_r printed; KIND is nonos (CC the
# nonos-cc of userland/nonos_musl, every object held to the native check)
# or host (the C compiler of the build machine, for the host R of the
# Linux reference). OUT gets lib/, include/ and bin/curl-config; each
# library is built once, its archive in OUT/lib saying it is there.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
[ "$#" -eq 3 ] || { echo "usage: libs.sh SRC OUT nonos|host" >&2; exit 2; }
SRC="$(cd "$1" && pwd)"
mkdir -p "$2/lib" "$2/include" "$2/build"
OUT="$(cd "$2" && pwd)"
KIND="$3"
JOBS="${JOBS:-2}"
A="${NONOS_R_ARCH:-x86_64}"
fail() { echo "nonos_r libs: $*" >&2; exit 1; }
step() { # LOG COMMAND...
	local log="$1"; shift
	"$@" > "$log" 2>&1 || { tail -n 30 "$log" >&2; case " $* " in *configure*) config_log . ;; esac; fail "failed: $*"; }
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
case "$KIND" in
	nonos)
		[ -x "${CC:-}" ] || fail "CC must name the nonos-cc of userland/nonos_musl"
		HOST=(--host="$A-linux-musl")
		OSSL="linux-$A"
		AR=llvm-ar RANLIB=llvm-ranlib NM=llvm-nm ;;
	host)
		CC="${CC:-cc}"
		HOST=()
		OSSL="linux-$(uname -m)"
		AR=ar RANLIB=ranlib NM=nm
		# The modules of the host R are shared objects that link these.
		export CFLAGS="-O2 -fPIC" ;;
	*) fail "KIND is nonos or host, not $KIND" ;;
esac
export CC AR RANLIB NM
fresh() { # TOP: a clean copy of SRC/TOP to build in, as the trees are shared
	rm -rf "${OUT:?}/build/$1"
	cp -a "$SRC/$1" "$OUT/build/$1"
	cd "$OUT/build/$1"
}
if [ ! -f "$OUT/lib/libz.a" ]; then
	fresh zlib-1.3.1
	step configure.log ./configure --static --prefix="$OUT"
	step make.log make -j"$JOBS" libz.a
	step install.log make install
fi
if [ ! -f "$OUT/lib/libbz2.a" ]; then
	fresh bzip2-1.0.8
	step make.log make CC="$CC" AR="$AR" RANLIB="$RANLIB" CFLAGS="-O2 -fPIC -D_FILE_OFFSET_BITS=64" libbz2.a
	cp bzlib.h "$OUT/include/"
	cp libbz2.a "$OUT/lib/"
fi
autolib() { # TOP ARCHIVE CONFIGURE-ARGS...
	local top="$1" lib="$2"; shift 2
	[ -f "$OUT/lib/$lib" ] && return
	fresh "$top"
	step configure.log ./configure "${HOST[@]}" --prefix="$OUT" --disable-shared --enable-static "$@"
	step make.log make -j"$JOBS"
	step install.log make install
}
autolib xz-5.8.1 liblzma.a --disable-xz --disable-xzdec --disable-lzmadec \
	--disable-lzmainfo --disable-scripts --disable-doc --disable-nls
# Every pattern R code runs reaches pcre2; no JIT, as NONOS maps no memory
# both writable and executable.
autolib pcre2-10.46 libpcre2-8.a --disable-jit --enable-pcre2-8 --disable-pcre2-16 \
	--disable-pcre2-32 --disable-pcre2grep-libz --disable-pcre2grep-libbz2
if [ ! -f "$OUT/lib/libssl.a" ]; then
	fresh openssl-3.5.10
	step configure.log perl ./Configure "$OSSL" \
		no-shared no-dso no-async no-engine no-afalgeng no-tests no-docs no-apps \
		no-secure-memory --prefix="$OUT" --openssldir=/etc/ssl --libdir=lib -fPIC
	step make.log make -j"$JOBS" build_libs
	step install.log make install_dev
fi
if [ ! -f "$OUT/lib/libcurl.a" ]; then
	fresh curl-8.14.1
	cross=()
	[ "$KIND" = host ] || cross=(-DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR="$A")
	# http, https and file alone: no LDAP, SSH, IDN, PSL, HTTP/2 or
	# compression library past zlib, none of which R asks for. A native
	# build off Debian would install into lib64.
	step configure.log "${NONOS_CMAKE:-cmake}" -S . -B b -G Ninja "${cross[@]}" \
		-DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$OUT" -DCMAKE_INSTALL_LIBDIR=lib \
		-DCMAKE_PREFIX_PATH="$OUT" \
		-DCMAKE_POSITION_INDEPENDENT_CODE=ON \
		-DCMAKE_C_COMPILER="$CC" -DCMAKE_AR="$(command -v "$AR")" -DCMAKE_RANLIB="$(command -v "$RANLIB")" \
		-DBUILD_SHARED_LIBS=OFF -DBUILD_STATIC_LIBS=ON \
		-DBUILD_CURL_EXE=OFF -DBUILD_TESTING=OFF -DBUILD_LIBCURL_DOCS=OFF -DBUILD_MISC_DOCS=OFF \
		-DENABLE_CURL_MANUAL=OFF -DCURL_USE_OPENSSL=ON -DOPENSSL_ROOT_DIR="$OUT" \
		-DOPENSSL_USE_STATIC_LIBS=ON -DCURL_ZLIB=ON -DCURL_BROTLI=OFF -DCURL_ZSTD=OFF \
		-DUSE_NGHTTP2=OFF -DUSE_LIBIDN2=OFF -DCURL_USE_LIBPSL=OFF -DCURL_USE_LIBSSH2=OFF \
		-DCURL_DISABLE_LDAP=ON -DCURL_DISABLE_LDAPS=ON -DCURL_CA_BUNDLE=/etc/ssl/certs/ca-certificates.crt
	step make.log "${NONOS_CMAKE:-cmake}" --build b -j"$JOBS"
	step install.log "${NONOS_CMAKE:-cmake}" --install b
fi
[ -x "$OUT/bin/curl-config" ] || fail "curl installed no curl-config"
libs=(libz.a libbz2.a liblzma.a libpcre2-8.a libcrypto.a libssl.a libcurl.a)
for l in "${libs[@]}"; do [ -f "$OUT/lib/$l" ] || fail "no $OUT/lib/$l"; done
# The build trees, about 270 MB, are of no use once the archives are whole.
rm -rf "${OUT:?}/build"
if [ "$KIND" = nonos ]; then
	(cd "$OUT/lib" && bash "$ROOT/tools/nonos-native-check" objects "$A" "${libs[@]}") > "$OUT/native"
fi
echo "nonos_r libs: ${libs[*]} for $KIND in $OUT/lib"
