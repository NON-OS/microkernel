# Sourced by build.sh. OpenSSL for NONOS: the libraries only (no apps, docs or
# tests). Its secure heap locks pages with mlock through the headers of Linux,
# and its async jobs swap stacks with makecontext; NONOS has neither, so both
# are left out (no-secure-memory, no-async). No engines or loadable modules:
# NONOS loads no shared objects.
#
# OpenSSL compiles its prefix into libcrypto as text: OPENSSLDIR, where the
# default certificate file and directory are looked for, ENGINESDIR and
# MODULESDIR. Configured with the prefix it was installed to, that was the
# build directory, a path that differs on every build machine and exists on
# no NONOS machine. It is configured for /usr and /etc/ssl, as the interpreter
# is for /usr, and installed under DESTDIR; the headers and the two archives
# are then laid in $DEPS, where the configure of CPython is pointed.
# shellcheck shell=bash
if [ ! -f "$DEPS/lib/libssl.a" ]; then
	rm -rf "$OUT/src/openssl-$OPENSSL" "$OUT/openssl-root"
	tar -xzf "$OPENSSL_TAR" -C "$OUT/src"
	cd "$OUT/src/openssl-$OPENSSL"
	# The CPU features of arm64 from getauxval, not from a caught SIGILL.
	[ "$ARCH" != aarch64 ] || patch -p1 --forward --quiet < "$HERE/openssl-armcap.patch"
	# Through perl itself: Configure #! names /usr/bin/env, which a Nix
	# build sandbox has none of.
	step configure.log env CC="$CC_NEUTRAL" AR=llvm-ar RANLIB=llvm-ranlib perl ./Configure "linux-$ARCH" \
		no-shared no-dso no-async no-engine no-afalgeng no-tests no-docs no-apps \
		no-secure-memory --prefix=/usr --openssldir=/etc/ssl --libdir=lib
	step make.log make -j"$JOBS" build_libs
	step install.log make install_dev DESTDIR="$OUT/openssl-root"
	mkdir -p "$DEPS/lib" "$DEPS/include"
	cp -R "$OUT/openssl-root/usr/include/openssl" "$DEPS/include/"
	# libssl.a last: it is what says the library is there.
	cp "$OUT/openssl-root/usr/lib/libcrypto.a" "$DEPS/lib/"
	cp "$OUT/openssl-root/usr/lib/libssl.a" "$DEPS/lib/"
fi
