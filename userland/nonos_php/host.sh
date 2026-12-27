#!/usr/bin/env bash
# The php of the build machine, the same pinned release over the stock
# musl the NONOS C library is made from:
#   userland/nonos_php/host.sh HOST
# Built once into HOST/build, configure run there on the build machine
# with the arguments of configure.args, over zlib built into HOST/deps;
# every program it builds is a static program on that musl
# (userland/nonos_lua/test/host-musl.sh makes the compiler, HOST/musl).
# test/run.sh runs its php, which makes the Linux calls the NONOS C library
# is asked in its place, under the call probe, and suite/host.sh links the
# php-test runner in it for the Linux reference. Prints HOST/build.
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
mkdir -p "$1"
HOST="$(cd "$1" && pwd)"
JOBS="${JOBS:-2}"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_php "$ROOT/target/php" --cache "$CACHE")"
ZSRC="$(cd "$ROOT/tools" && python3 -m nonos_php --zlib "$ROOT/target/php" --cache "$CACHE")"
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "$HOST/musl")"
B="$HOST/build"
# The build is whole once its stamp names this release, this script and
# these arguments; anything else is built again from the start.
STAMP="$(cat "$PRISTINE/.nonos-unpacked" "$HERE/host.sh" "$HERE/configure.args" "$HERE/zlib.sh" | sha256sum)"
if [ "$(cat "$B/.nonos-built" 2>/dev/null)" != "$STAMP" ]; then
	rm -rf "$B"
	bash "$HERE/zlib.sh" "$ZSRC" "$HOST/deps" "$HCC" x86_64 > "$HOST/zlib.log" 2>&1 ||
		{ tail -n 30 "$HOST/zlib.log" >&2; exit 1; }
	cp -Rp "$PRISTINE" "$B"
	mapfile -t args < <(grep -v '^#' "$HERE/configure.args")
	# Only the musl sysroot and the zlib of HOST/deps are searched: no
	# library of the build machine is linked.
	(cd "$B" && ./configure CC="$HCC" AR=llvm-ar RANLIB=llvm-ranlib PKG_CONFIG=false \
		ZLIB_CFLAGS="-I$HOST/deps/include" ZLIB_LIBS="-L$HOST/deps/lib -lz" "${args[@]}") \
		> "$HOST/configure.log" 2>&1 || { tail -n 30 "$HOST/configure.log" >&2; config_log "$B"; exit 1; }
	make -C "$B" -j"$JOBS" > "$HOST/make.log" 2>&1 || { tail -n 30 "$HOST/make.log" >&2; exit 1; }
	echo "$STAMP" > "$B/.nonos-built"
fi
echo "$B"
