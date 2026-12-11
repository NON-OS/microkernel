#!/usr/bin/env bash
# The perl of the build machine, the same pinned release over the stock
# musl the NONOS C library is made from:
#   userland/nonos_perl/host.sh HOST
# Built once into HOST/build: Configure runs there, on the build machine,
# with the static extensions of ext.list and no dynamic loading, and every
# program it builds is a static program on that musl
# (userland/nonos_lua/test/host-musl.sh makes the compiler, HOST/musl).
# build.sh takes its config.sh, its miniperl and its generate_uudmap for
# the cross build of the NONOS perl; test/run.sh runs its perl, which makes
# the Linux calls the NONOS C library is asked in its place, under the call
# probe. Prints HOST/build.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "$1"
HOST="$(cd "$1" && pwd)"
JOBS="${JOBS:-2}"
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_perl "$ROOT/target/perl" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "$HOST/musl")"
S="$HOST/musl/sysroot"
B="$HOST/build"
# The build is whole once its stamp names this release, this script and
# this extension list; anything else is built again from the start.
STAMP="$(cat "$PRISTINE/.nonos-unpacked" "$HERE/host.sh" "$HERE/ext.list" | sha256sum)"
if [ "$(cat "$B/.nonos-built" 2>/dev/null)" != "$STAMP" ]; then
	rm -rf "$B"
	cp -Rp "$PRISTINE" "$B"
	EXT="$(grep -v '^#' "$HERE/ext.list" | paste -sd' ')"
	# musl declares eaccess and the other GNU functions Configure finds only
	# under _GNU_SOURCE. Only the musl sysroot is searched: no library of
	# the build machine is linked.
	(cd "$B" && sh Configure -des -Dcc="$HCC" -Dld="$HCC" -Dprefix=/usr -Uusedl -Uuseithreads \
		-Doptimize=-O2 -Accflags=-D_GNU_SOURCE -Dlibc="$S/lib/libc.a" -Dlibpth="$S/lib" \
		-Dldflags="-L$S/lib" -Dlocincpth=' ' -Dloclibpth=' ' -Dglibpth=' ' -Dlibs=-lm -Uusenm \
		-Dman1dir=none -Dman3dir=none -Uinstallusrbinperl -Donlyextensions="$EXT") \
		> "$HOST/configure.log" 2>&1 || { tail -n 30 "$HOST/configure.log" >&2; exit 1; }
	make -C "$B" -j"$JOBS" > "$HOST/make.log" 2>&1 || { tail -n 30 "$HOST/make.log" >&2; exit 1; }
	ln -sf ../perl "$B/t/perl"
	echo "$STAMP" > "$B/.nonos-built"
fi
echo "$B"
