#!/usr/bin/env bash
# Build PHP for NONOS: the pinned release (tools/nonos_php) compiled by
# nonos-cc against the NONOS C library, with no change to its source.
#   userland/nonos_php/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_php) or aarch64
# (target/nonos_php-aarch64); the C library for the same machine comes
# first: NONOS_MUSL (default target/nonos_musl, or target/nonos_musl-aarch64).
# A cross build: configure runs on the build machine with --host, the
# arguments of configure.args and the answers of config.nonos for what it
# cannot find out without running a NONOS program; zlib comes first, built
# by zlib.sh with the same nonos-cc into OUT/deps.
# Output: OUT/php, a static PIE, and OUT/build, the build tree with
# libs/libphp.a, the embed library suite/ links php-test against. Every
# object and archive of the build and libz.a are refused if one traps into
# the kernel by itself, and php is kept only as a static PIE with relative
# relocations alone whose every trap is a function of the NONOS C library
# (tools/nonos-native-check); what that check printed is kept in OUT/native.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_php: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_php$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
JOBS="${JOBS:-2}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
for f in "$MUSL/sysroot/lib/libc.a" "$MUSL/nonos-cc"; do
	[ -e "$f" ] || { echo "nonos_php: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done
MUSL="$(cd "$MUSL" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"

# Runs a step with its output in LOG, and on failure shows the end of it.
step() { # LOG COMMAND...
	local log="$1"; shift
	if ! "$@" > "$log" 2>&1; then
		echo "nonos_php: failed: $*" >&2
		tail -n 40 "$log" >&2
		case " $* " in *configure*) config_log . ;; esac
		exit 1
	fi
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

PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_php "$ROOT/target/php" --cache "$CACHE")"
ZSRC="$(cd "$ROOT/tools" && python3 -m nonos_php --zlib "$ROOT/target/php" --cache "$CACHE")"
CC="$MUSL/nonos-cc"
B="$OUT/build" D="$OUT/deps"
rm -rf "$B" "$OUT/php" "$OUT/native"
step "$OUT/zlib.log" bash "$HERE/zlib.sh" "$ZSRC" "$D" "$CC" "$ARCH"
cp -Rp "$PRISTINE" "$B"
mapfile -t args < <(grep -hv '^#' "$HERE/configure.args" "$HERE/config.nonos")
cd "$B"
# Every tool named: configure would otherwise look for the ones prefixed
# with the triple, which no toolchain here provides.
step "$OUT/configure.log" ./configure --host="$ARCH-unknown-linux-musl" --build="$(uname -m)-pc-linux-gnu" \
	CC="$CC" AR=llvm-ar RANLIB=llvm-ranlib NM=llvm-nm STRIP=llvm-strip OBJDUMP=llvm-objdump LD=ld.lld \
	PKG_CONFIG=false ZLIB_CFLAGS="-I$D/include" ZLIB_LIBS="-L$D/lib -lz" "${args[@]}"
step "$OUT/make.log" make -j"$JOBS"
# The machine of the build, which suite/build.sh holds a run for.
echo "$ARCH" > "$B/.nonos-arch"

# Every object and archive the build made, libphp.a and zlib among them,
# holds no trap of its own; then the program.
mapfile -t objs < <(find "$B" \( -name '*.o' -o -name '*.a' \) -type f | LC_ALL=C sort)
[ ${#objs[@]} -gt 0 ] || { echo "nonos_php: the build made no object" >&2; exit 1; }
bash "$CHECK" objects "$ARCH" "${objs[@]}" "$D/lib/libz.a" > "$OUT/native"
bash "$CHECK" program "$ARCH" "$B/sapi/cli/php" "$MUSL" >> "$OUT/native"
cp "$B/sapi/cli/php" "$OUT/php"
echo "nonos_php: $OUT/php for $ARCH, $(basename "$PRISTINE"), C library $MUSL/sysroot"
