#!/usr/bin/env bash
# The Zig std test suite as one program, run by runner.zig:
#   userland/nonos_zig/std/build.sh OUT nonos [ARCH]   OUT/zig-std for NONOS
#   userland/nonos_zig/std/build.sh OUT linux          OUT/zig-std-linux, the reference
# ARCH is x86_64 (the default) or aarch64.
# Both come from the library of the pinned source release (tools/nonos_zig
# --source), which carries the tests and their data. For NONOS the library is
# patched as userland/nonos_zig/build.sh patches it, the program links the
# NONOS C library and its start files, and it is kept only as a static PIE
# with relative relocations alone and every trap into the kernel inside the C
# library (check-built.sh). The Linux one is the stock library on the C
# library Zig carries, run on this host as the reference, on x86_64 alone.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$1" KIND="${2:-nonos}" ARCH="${3:-x86_64}"
case "$KIND-$ARCH" in
*-x86_64) SUFFIX="" ;;
nonos-aarch64) SUFFIX="-aarch64" ;;
*) echo "nonos_zig std: no $KIND build for $ARCH (nonos: x86_64, aarch64; linux: x86_64)" >&2; exit 2 ;;
esac
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
ZIG="$(cd "$ROOT/tools" && python3 -m nonos_zig "$ROOT/target/zig" --cache "$CACHE")"
SRC="$(cd "$ROOT/tools" && python3 -m nonos_zig "$ROOT/target/zig" --cache "$CACHE" --source)"
export ZIG_GLOBAL_CACHE_DIR="$OUT/cache-$KIND" ZIG_LOCAL_CACHE_DIR="$OUT/cache-$KIND"
build() { # LIB BIN [flags]
	local lib="$1" bin="$2"
	shift 2
	"$ZIG" test --zig-lib-dir "$lib" -target "$ARCH-linux-musl" -lc -static -O ReleaseSafe \
		--test-runner "$HERE/runner.zig" "$@" "$lib/std/std.zig" --test-no-exec -femit-bin="$bin"
}
case "$KIND" in
linux)
	build "$SRC" "$OUT/zig-std-linux"
	echo "nonos_zig std: $OUT/zig-std-linux" ;;
nonos)
	MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
	SYSROOT="$MUSL/sysroot"
	[ -e "$SYSROOT/lib/libc.a" ] || { echo "nonos_zig std: build userland/nonos_musl first" >&2; exit 1; }
	rm -rf "$OUT/lib"
	cp -R "$SRC" "$OUT/lib"
	for p in std-syscall.patch std-syscall-aarch64.patch; do
		patch -d "$OUT" -p1 -f -F 0 < "$HERE/../$p" >/dev/null
	done
	bash "$HERE/../libc-layout.sh" "$OUT" "$SYSROOT" "$ARCH"
	rm -f "$OUT/zig-std"
	build "$OUT/lib" "$OUT/zig-std.unchecked" --libc "$OUT/libc.txt" -fPIE -fcompiler-rt -z max-page-size=4096
	bash "$HERE/check-built.sh" "$OUT/zig-std.unchecked" "$SYSROOT"
	mv "$OUT/zig-std.unchecked" "$OUT/zig-std"
	echo "nonos_zig std: $OUT/zig-std" ;;
*) echo "nonos_zig std: build for nonos or linux, not $KIND" >&2; exit 2 ;;
esac
