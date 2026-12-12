#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Build node for NONOS: the pinned Node.js release (tools/nonos_node) with
# patches/ applied, configured by configure.args as one static PIE with V8
# jitless (no Sparkplug, Maglev, Turbofan or WebAssembly), compiled by
# nonos-cc and nonos-c++ on the NONOS C library and C++ runtime, and linked
# with the libuv.a of build-libuv.sh.
#   userland/nonos_node/build-node.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_node-build) or aarch64
# (target/nonos_node-build-aarch64). For the same arch these come first:
# NONOS_MUSL (target/nonos_musl), NONOS_LIBCXX (target/nonos_libcxx) and
# NONOS_UV (target/nonos_node), as userland/nonos_musl/build.sh,
# userland/nonos_libcxx/build.sh and build-libuv.sh make them, each with
# the -aarch64 suffix past x86_64. clang 19.1 or later is on PATH.
# Output: OUT/node, checked by check-native.sh, and OUT/src, the tree.
# The build is a cross build: the programs it runs (torque, mksnapshot,
# node_js2c) are built by clang for the build machine, as patch 0003 has it.
# The build is long: two jobs, niced, and it stops under 12 GB free.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" CPU=x64 ;;
	aarch64) SUFFIX="-aarch64" CPU=arm64 ;;
	*) echo "nonos_node: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_node-build$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
LIBCXX="${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx$SUFFIX}"
UV="${NONOS_UV:-$ROOT/target/nonos_node$SUFFIX}"
fail() { echo "nonos_node: $*" >&2; exit 1; }
for f in "$MUSL/nonos-cc" "$LIBCXX/nonos-c++" "$LIBCXX/sysroot/lib/libc++.a" "$UV/libuv.a" "$UV/include/uv.h"; do
	[ -e "$f" ] || fail "$f missing: build userland/nonos_musl, userland/nonos_libcxx and build-libuv.sh first"
done
grep -q -- "--target=$ARCH-" "$MUSL/nonos-cc" || fail "$MUSL is not built for $ARCH"
# node, V8 and the size of uv_loop_t read __linux__: the libuv of the poll
# build is not the one node is compiled against (README.md).
[ "$(cat "$UV/backend")" = epoll ] || fail "$UV holds the poll build of libuv; node needs the epoll build"
major="$(clang -dumpversion | cut -d. -f1)"
[ "$major" -ge 19 ] || fail "clang $major on PATH: Node.js 26 needs clang 19.1 or later"
mkdir -p "$OUT/bin" "$OUT/lib"
OUT="$(cd "$OUT" && pwd)"
UV="$(cd "$UV" && pwd)"

room() { # STAGE: stop before a stage that would start under 12 GB free.
	local free
	free="$(df --output=avail -BG "$OUT" | tail -1 | tr -dc 0-9)"
	[ "$free" -ge 12 ] || fail "$free GB free before $1: stopped (12 GB wanted)"
}

room fetch
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_node node "$OUT/pristine" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
# The source, copied and patched with no fuzz: a release whose file moved
# under a patch stops the build. The copy is kept while the patches are the
# same, so a second run compiles only what changed.
SRC="$OUT/src"
PATCHES="$(cat "$HERE"/patches/*.patch | sha256sum | cut -d' ' -f1)"
if [ "$(cat "$SRC/.nonos-patches" 2>/dev/null)" != "$PATCHES" ]; then
	rm -rf "$SRC"
	cp -a "$PRISTINE" "$SRC"
	for p in "$HERE"/patches/*.patch; do
		patch -d "$SRC" -p1 -f -F 0 -s < "$p"
	done
	echo "$PATCHES" > "$SRC/.nonos-patches"
fi

# The compilers of the target: the NONOS drivers with the headers of the
# Linux kernel node and its dependencies read (include/linux here). A link
# finds OUT/lib: the gyp files name -ldl, -lm, -lrt, -lpthread and
# -latomic, whose functions the NONOS C library holds in libc.a and
# compiler-rt in the builtins the drivers link, so each is an empty archive.
driver() { # NAME DRIVER: OUT/bin/NAME.
	printf '#!/usr/bin/env bash\nlink=-L%q\nfor a in "$@"; do case "$a" in -c|-S|-E|-M|-MM) link= ;; esac; done\n' \
		"$OUT/lib" > "$OUT/bin/$1"
	printf 'exec %q -isystem %q ${link:+"$link"} "$@"\n' "$2" "$HERE/include" >> "$OUT/bin/$1"
	chmod +x "$OUT/bin/$1"
}
driver cc "$MUSL/nonos-cc"
driver c++ "$LIBCXX/nonos-c++"
for l in dl m rt pthread atomic; do
	rm -f "$OUT/lib/lib$l.a"
	llvm-ar rc "$OUT/lib/lib$l.a"
done

# configure and the makefiles it writes both read these.
export CC="$OUT/bin/cc" CXX="$OUT/bin/c++" LINK="$OUT/bin/c++" AR=llvm-ar
export CC_host=clang CXX_host=clang++ LINK_host=clang++ AR_host=llvm-ar
room configure
# shellcheck disable=SC2046
( cd "$SRC" && python3 configure.py $(sed -e '/^#/d' -e "s|@CPU@|$CPU|g" -e "s|@UV@|$UV|g" "$HERE/configure.args") ) \
	> "$OUT/configure.log" 2>&1 || { tail -30 "$OUT/configure.log" >&2; exit 1; }
# Before any compiling: the makefiles must link node with turbofan-disabled
# and no object of Turbofan, Sparkplug, Maglev or WebAssembly.
( cd "$ROOT/tools" && python3 -m nonos_node.linked "$SRC/out" ) || fail "node would link a compiler"
room make
nice -n 10 make -C "$SRC/out" BUILDTYPE=Release -j"${JOBS:-2}" node > "$OUT/build.log" 2>&1 ||
	{ grep -n -B2 -A12 -m3 'error:' "$OUT/build.log" >&2; tail -5 "$OUT/build.log" >&2; exit 1; }
cp "$SRC/out/Release/node" "$OUT/node"
# No object may trap into the kernel by itself, the program must be one
# NONOS loads, and V8 must hold no compiler: check-native.sh refuses the
# build otherwise.
NONOS_MUSL="$MUSL" NONOS_UV="$UV" bash "$HERE/check-native.sh" "$OUT" "$ARCH"
echo "nonos_node: $OUT/node for $ARCH, $(stat -c %s "$OUT/node") bytes"
