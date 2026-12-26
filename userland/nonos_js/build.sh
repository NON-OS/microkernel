#!/usr/bin/env bash
# Build js, the standalone JavaScript runtime for NONOS: QuickJS-ng qjs
# with its std and os modules, against the NONOS C library
# (userland/nonos_musl), as one static program. The engine the browser
# embeds (userland/nonos_qjs) is the same release, built there without a C
# library; this is the command a terminal or an agent runs scripts with.
#
#   userland/nonos_js/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_js) or aarch64
# (target/nonos_js-aarch64).
# It needs userland/nonos_musl/build.sh to have run for the same arch
# (target/nonos_musl, or target/nonos_musl-<arch> past x86_64), or NONOS_CC
# naming its nonos-cc. QJS_DIR names a directory already holding the pinned
# files instead of fetching them.
# Output: $OUT/bin/js, stripped, and $OUT/js.full, the same with its symbols.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "build.sh: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_js$SUFFIX}"
CC_NONOS="${NONOS_CC:-$ROOT/target/nonos_musl$SUFFIX/nonos-cc}"
# Both made absolute: the compile runs from the source directory.
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
case "$CC_NONOS" in /*) ;; *) CC_NONOS="$PWD/$CC_NONOS" ;; esac
[ -x "$CC_NONOS" ] || { echo "build.sh: no $CC_NONOS; run userland/nonos_musl/build.sh first" >&2; exit 1; }

# QuickJS-ng 0.15.1, the release userland/nonos_qjs vendors. The amalgam is
# the asset of the release; qjs.c, the two files it includes from gen/ and
# cutils.h are the sources of the tag. Each sum is of the file as the release and
# the tag served it, pinned from then on.
V=0.15.1
REL="https://github.com/quickjs-ng/quickjs/releases/download/v$V"
TAG="https://raw.githubusercontent.com/quickjs-ng/quickjs/v$V"
FILES=(
	"quickjs-amalgam.zip $REL/quickjs-amalgam.zip d4dbf9cbf7a855c790d3c4c468ac45b00371d56fd8ae26e1aaa1d336efc589d8"
	"qjs.c $TAG/qjs.c 11f56509a309519e27b15db713c0cc93f762e74aa4ad29b2ea850777aebeaa64"
	"gen/repl.c $TAG/gen/repl.c b892f1916256dd378a97bb090f4fc6a28fc02a1bfe19c4d5f87b3a6c140d389a"
	"gen/standalone.c $TAG/gen/standalone.c 657a656b255bbd07f535e0888e3ee1783c8560be59ae67f5a0a667d2487b176d"
	"cutils.h $TAG/cutils.h b93331edd1bf86e1c0b516657d0b16b95bba5f24d799d9824df16f903173b5c2"
)
DL="${QJS_DIR:-$OUT/dl}"
mkdir -p "$DL/gen"
for f in "${FILES[@]}"; do
	read -r name url sum <<< "$f"
	[ -f "$DL/$name" ] || { curl -fsSL --retry 5 --retry-delay 10 -o "$DL/$name.part" "$url"; mv "$DL/$name.part" "$DL/$name"; }
	echo "$sum  $DL/$name" | sha256sum -c --quiet -
done

SRC="$OUT/src"
rm -rf "$SRC"
mkdir -p "$SRC/gen" "$OUT/bin"
unzip -q -o "$DL/quickjs-amalgam.zip" -d "$SRC"
cp "$DL/qjs.c" "$DL/cutils.h" "$SRC/"
cp "$DL/gen/repl.c" "$DL/gen/standalone.c" "$SRC/gen/"
# What NONOS needs changed, each patch saying why; each takes effect only
# under __NONOS__.
for p in "$HERE"/patches/*.patch; do
	patch -d "$SRC" -p1 --forward --quiet < "$p"
done
# QJS_BUILD_LIBC brings in the std and os modules the amalgam carries.
cd "$SRC"
"$CC_NONOS" -O2 -D_GNU_SOURCE -D__NONOS__ -DQJS_BUILD_LIBC -I. -o "$OUT/js.full" \
	quickjs-amalgam.c qjs.c gen/repl.c gen/standalone.c
# Native or not built: a static PIE for $ARCH with only relative relocations,
# every trap into the kernel (syscall, or svc on aarch64) in the C library.
rm -f "$OUT/bin/js"
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$OUT/js.full" "$(dirname "$CC_NONOS")"
llvm-strip -o "$OUT/bin/js" "$OUT/js.full"
echo "nonos_js: $OUT/bin/js ($ARCH)"
