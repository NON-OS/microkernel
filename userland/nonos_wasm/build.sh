#!/usr/bin/env bash
# Build wasm, the WebAssembly runtime for NONOS: wasm3 0.5.0 interpreter
# and command-line program with this tree WASI preview 1 (wasi/) in place
# of wasm3, against the NONOS C library (userland/nonos_musl), as one
# static program.
#   userland/nonos_wasm/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_wasm) or aarch64
# (target/nonos_wasm-aarch64).
# It needs userland/nonos_musl/build.sh to have run for the same arch
# (target/nonos_musl, or target/nonos_musl-<arch> past x86_64), or NONOS_CC
# naming a C compiler for it; NONOS_CC=cc builds the same program for this
# host, which test.sh runs. WASM3_DIR names a directory already holding the
# pinned files instead of fetching them.
# Output: $OUT/bin/wasm, stripped when it is for NONOS, and $OUT/wasm.full,
# the same with its symbols.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "build.sh: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_wasm$SUFFIX}"
CC_NONOS="${NONOS_CC:-$ROOT/target/nonos_musl$SUFFIX/nonos-cc}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
case "$CC_NONOS" in /*) ;; */*) CC_NONOS="$PWD/$CC_NONOS" ;; esac
command -v "$CC_NONOS" > /dev/null || { echo "build.sh: no $CC_NONOS; run userland/nonos_musl/build.sh first" >&2; exit 1; }

# Every file is that of the v0.5.0 tag, each held to the sum sources.sha256 pins.
TAG="https://raw.githubusercontent.com/wasm3/wasm3/v0.5.0"
DL="${WASM3_DIR:-$OUT/dl}"
while read -r sum name; do
	mkdir -p "$DL/$(dirname "$name")"
	[ -f "$DL/$name" ] || { curl -fsSL --retry 5 --retry-delay 10 -o "$DL/$name.part" "$TAG/$name"; mv "$DL/$name.part" "$DL/$name"; }
	echo "$sum  $DL/$name" | sha256sum -c --quiet -
done < "$HERE/sources.sha256"

SRC="$OUT/src"
rm -rf "$SRC"
mkdir -p "$SRC" "$OUT/bin"
# Only the pinned files: a WASM3_DIR holding more brings nothing else in.
while read -r _ name; do
	mkdir -p "$SRC/$(dirname "$name")"
	cp "$DL/$name" "$SRC/$name"
done < "$HERE/sources.sha256"
for p in "$HERE"/patches/*.patch; do
	patch -d "$SRC" -p1 --forward --quiet < "$p"
done
# wasi/ comes first on the include path, so the m3_api_wasi.h of main.c is this
# those of layer; the m3_api_wasi.c of wasm3 is not fetched at all.
cd "$SRC"
"$CC_NONOS" -std=gnu11 -O2 -D__NONOS__ -Dd_m3HasWASI \
	-I"$HERE/wasi" -Isource -o "$OUT/wasm.full" \
	source/*.c "$HERE"/wasi/*.c platforms/app/main.c -lm
# For NONOS, native or not built: a static PIE for $ARCH with only relative
# relocations, every trap into the kernel (syscall, or svc on aarch64) in
# the C library. The host build is an ordinary program of the build machine.
rm -f "$OUT/bin/wasm"
case "$CC_NONOS" in
*/nonos-cc)
	bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$OUT/wasm.full" "$(dirname "$CC_NONOS")"
	llvm-strip -o "$OUT/bin/wasm" "$OUT/wasm.full" ;;
*) cp "$OUT/wasm.full" "$OUT/bin/wasm" ;;
esac
echo "nonos_wasm: $OUT/bin/wasm ($ARCH)"
