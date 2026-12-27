#!/usr/bin/env bash
# Build OpenJDK for NONOS: the pinned release (tools/nonos_java) with
# patches/ applied, HotSpot (the Zero variant, with libffi from libffi.sh)
# and the native libraries of NATIVE_MODULES as static archives, compiled by
# nonos-cc and nonos-c++ and linked with the launcher into one static
# position-independent program, since NONOS has no shared libraries (see
# README.md).
#   userland/nonos_java/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_java); aarch64 has no
# port yet. The NONOS C library and C++ runtime come first: NONOS_MUSL
# (default target/nonos_musl) and NONOS_LIBCXX (target/nonos_libcxx), as
# their build.sh make them. Output: OUT/jdk (bin/java, lib/modules, conf)
# and OUT/build, the OpenJDK build directory check-native.sh reads.
# The build is long: two jobs, niced, and it stops under 12 GB of free disk.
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
ARCH="${2:-x86_64}"
[ "$ARCH" = x86_64 ] || { echo "nonos_java: no port for $ARCH yet (x86_64)" >&2; exit 2; }
[ "$(uname -m)" = x86_64 ] || { echo "nonos_java: the pinned boot JDK is the x86_64-linux build" >&2; exit 2; }
OUT="${1:-$ROOT/target/nonos_java}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
LIBCXX="${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
for f in "$MUSL/nonos-cc" "$LIBCXX/nonos-c++" "$LIBCXX/sysroot/lib/libc++.a"; do
	[ -e "$f" ] || { echo "nonos_java: $f missing: build userland/nonos_musl and userland/nonos_libcxx first" >&2; exit 1; }
done
# The modules whose native libraries are built and linked in. java.desktop
# and the other modules with native code are left out (README.md).
NATIVE_MODULES="${NATIVE_MODULES:-java.base java.instrument java.management java.prefs java.rmi \
jdk.attach jdk.jdwp.agent jdk.management jdk.net jdk.security.auth}"

room() { # STAGE: stop before a stage that would start under 12 GB free.
	local free
	free="$(df --output=avail -BG "$OUT" | tail -1 | tr -dc 0-9)"
	[ "$free" -ge 12 ] || { echo "nonos_java: $free GB free before $1: stopped (12 GB wanted)" >&2; exit 3; }
}

room fetch
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_java source "$OUT/pristine" --cache "$CACHE")"
BOOT="$(cd "$ROOT/tools" && python3 -m nonos_java bootjdk "$OUT/bootjdk" --cache "$CACHE")"

# The source, copied and patched with no fuzz: a release whose file moved
# under a patch stops the build. The copy is kept while the patches are the
# same, so a second run compiles only what changed.
SRC="$OUT/src"
PATCHES="$(cat "$HERE"/patches/*.patch | sha256sum | cut -d' ' -f1)"
if [ "$(cat "$SRC/.nonos-patches" 2>/dev/null)" != "$PATCHES" ]; then
	rm -rf "$SRC"
	cp -a "$PRISTINE" "$SRC"
	for p in "$HERE"/patches/*.patch; do
		patch -d "$SRC" -p1 -f -F 0 < "$p" >/dev/null
	done
	# zlib, which OpenJDK carries in its tree and the Debian tarball leaves out.
	( cd "$ROOT/tools" && python3 -m nonos_java zlib "$OUT/zlib" --cache "$CACHE" --into "$SRC" ) >/dev/null
	echo "$PATCHES" > "$SRC/.nonos-patches"
fi

# libffi for the Zero VM, built on the NONOS C library and checked.
room libffi
LIBFFI="$OUT/libffi"
bash "$HERE/libffi.sh" "$LIBFFI" "$MUSL" "$CACHE" > "$OUT/libffi.log" 2>&1 || { cat "$OUT/libffi.log"; exit 1; }

# The JVM settings of the build machine are not for this build.
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS
B="$OUT/build"
mkdir -p "$B"
room configure
# The compilers of the build machine: clang and clang++ on PATH, or the ones
# NONOS_BUILD_CC and NONOS_BUILD_CXX name (a Nix build, whose clang on PATH
# is the unwrapped one nonos-cc drives).
BUILD_CC="${NONOS_BUILD_CC:-$(command -v clang)}" BUILD_CXX="${NONOS_BUILD_CXX:-$(command -v clang++)}"
( cd "$B" && bash "$SRC/configure" $(sed -e '/^#/d' -e "s|@BOOT@|$BOOT|g" -e "s|@SYSROOT@|$LIBCXX/sysroot|g" \
	-e "s|@CC@|$MUSL/nonos-cc|g" -e "s|@CXX@|$LIBCXX/nonos-c++|g" -e "s|@BUILD_CC@|$BUILD_CC|g" \
	-e "s|@BUILD_CXX@|$BUILD_CXX|g" -e "s|@LIBFFI@|$LIBFFI|g" "$HERE/configure.args") > "$OUT/configure.log" 2>&1 ) ||
	{ tail -40 "$OUT/configure.log"; config_log "$B"; exit 1; }

stage() { # NAME TARGET...: one make stage, its output in OUT/NAME.log.
	local name="$1"
	shift
	room "$name"
	nice -n 10 make -C "$B" JOBS=2 "$@" > "$OUT/$name.log" 2>&1 || { tail -60 "$OUT/$name.log"; exit 1; }
}
stage hotspot hotspot-static-libs
stage natives $(for m in $NATIVE_MODULES; do printf '%s-static-libs ' "$m"; done)
stage launcher static-launcher-only
stage java java copy gendata
room image
# bash, not the #! line: a Nix build sandbox has no /usr/bin/env.
bash "$HERE/image.sh" "$B" "$BOOT" "$OUT"
# No object may trap into the kernel by itself and the program must be one
# NONOS loads: check-native.sh refuses the build otherwise.
NONOS_MUSL="$MUSL" bash "$HERE/check-native.sh" "$OUT" "$ARCH"
echo "nonos_java: $OUT/jdk/bin/java for $ARCH, OpenJDK $(sed -n 's/^JAVA_VERSION=//p' "$OUT/jdk/release")"
