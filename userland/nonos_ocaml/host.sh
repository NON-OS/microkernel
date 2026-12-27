#!/usr/bin/env bash
# The OCaml of the build machine: the pinned release built for this Linux
# host and installed into HOST/prefix:
#   userland/nonos_ocaml/host.sh HOST
# OCaml builds a cross compiler only with a compiler of the same release
# for the build machine first in PATH (INSTALL.adoc of the release,
# "Building a cross compiler"); build.sh puts HOST/prefix/bin there. It is
# a tool of the build alone: no program of it is a NONOS program, and the
# Linux reference of ocaml-test links its objects with the stock musl
# instead (suite/host.sh). Built once; a build whose stamp names another
# release or another host.sh is built again from the start.
# Prints HOST/prefix.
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
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_ocaml "$ROOT/target/ocaml" --cache "$CACHE")"
P="$HOST/prefix"
STAMP="$(cat "$PRISTINE/.nonos-unpacked" "$HERE/host.sh" | sha256sum)"
if [ "$(cat "$P/.nonos-built" 2>/dev/null)" != "$STAMP" ]; then
	B="$HOST/build"
	rm -rf "$B" "$P"
	cp -Rp "$PRISTINE" "$B"
	# No zstd: the compressed marshalling of the build machine would ask
	# the cross compiler to link a library NONOS does not carry.
	(cd "$B" && ./configure --prefix="$P" --without-zstd --disable-ocamldoc \
		--disable-ocamldebug --disable-ocamltest) > "$HOST/configure.log" 2>&1 ||
		{ tail -n 30 "$HOST/configure.log" >&2; config_log "$B"; exit 1; }
	make -C "$B" -j"$JOBS" > "$HOST/make.log" 2>&1 || { tail -n 30 "$HOST/make.log" >&2; exit 1; }
	make -C "$B" install > "$HOST/install.log" 2>&1 || { tail -n 30 "$HOST/install.log" >&2; exit 1; }
	rm -rf "$B"
	echo "$STAMP" > "$P/.nonos-built"
fi
echo "$P"
