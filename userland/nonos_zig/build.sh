#!/usr/bin/env bash
# Build the NONOS Zig toolchain: the pinned Zig release (tools/nonos_zig)
# with a copy of its library whose Linux system-call layer is patched to go
# through the NONOS C library (std-syscall.patch), and nonos-zig, which
# compiles a Zig program against the NONOS C library and links it with
# nonos-cc (see README.md). Output: OUT/lib, OUT/libc.txt, OUT/nonos-zig.
#   userland/nonos_zig/build.sh [out-dir]  (default target/nonos_zig)
# The NONOS C library comes first: NONOS_MUSL (default target/nonos_musl),
# as userland/nonos_musl/build.sh makes it.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/target/nonos_zig}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
SYSROOT="$MUSL/sysroot"
for f in "$SYSROOT/lib/libc.a" "$SYSROOT/include/stdio.h" "$MUSL/nonos-cc"; do
	[ -e "$f" ] || { echo "nonos_zig: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done

# Only x86_64 has its system-call layer patched; a host or target that is
# not x86_64 stops here rather than build a program that traps as Linux.
[ "$(uname -m)" = x86_64 ] || { echo "nonos_zig: the pinned Zig is the x86_64-linux build" >&2; exit 2; }

ZIG="$(cd "$ROOT/tools" && python3 -m nonos_zig "$ROOT/target/zig" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
"$ZIG" version >/dev/null

# The library, copied and patched with no fuzz: a release whose file moved
# under the patch stops the build.
rm -rf "$OUT/lib"
cp -R "$(dirname "$ZIG")/lib" "$OUT/lib"
patch -d "$OUT" -p1 -f -F 0 < "$HERE/std-syscall.patch" >/dev/null

# Where Zig finds the C library: the NONOS sysroot, never its own musl.
# gcc_dir is required for a Linux target and holds no file Zig reads here.
cat > "$OUT/libc.txt" <<EOF
include_dir=$SYSROOT/include
sys_include_dir=$SYSROOT/include
crt_dir=$SYSROOT/lib
msvc_lib_dir=
kernel32_lib_dir=
gcc_dir=$SYSROOT/lib
darwin_sdk_dir=
EOF

sed -e "s|@BASH@|$(command -v bash)|g" -e "s|@ZIG@|$ZIG|g" -e "s|@LIB@|$OUT/lib|g" \
	-e "s|@LIBC@|$OUT/libc.txt|g" -e "s|@CC@|$MUSL/nonos-cc|g" -e "s|@CACHE@|$OUT/cache|g" \
	"$HERE/nonos-zig.in" > "$OUT/nonos-zig"
chmod +x "$OUT/nonos-zig"
echo "nonos_zig: $OUT/nonos-zig, zig $("$ZIG" version), C library $SYSROOT"
