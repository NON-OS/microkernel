#!/usr/bin/env bash
# Build the NONOS Zig toolchain: the pinned Zig release (tools/nonos_zig)
# with a copy of its library whose Linux system-call layer is patched to go
# through the NONOS C library (std-syscall.patch), and nonos-zig, which
# compiles a Zig program against the NONOS C library and links it with
# nonos-cc (see README.md). Output: OUT/lib, OUT/libc.txt, OUT/nonos-zig.
#   userland/nonos_zig/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_zig) or aarch64
# (target/nonos_zig-aarch64). The NONOS C library for the same machine comes
# first: NONOS_MUSL (default target/nonos_musl, or target/nonos_musl-aarch64),
# as userland/nonos_musl/build.sh makes it.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
# The trap each machine makes, which nonos-zig refuses in an object. LLVM's
# disassembler reads either machine's ELF on any build machine; binutils on
# x86_64 reads only x86, and the objdump of a Mac reads only its own format.
case "$ARCH" in
	x86_64) SUFFIX="" TRAP=syscall ;;
	aarch64) SUFFIX="-aarch64" TRAP=svc ;;
	*) echo "nonos_zig: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_zig$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
SYSROOT="$MUSL/sysroot"
for f in "$SYSROOT/lib/libc.a" "$SYSROOT/include/stdio.h" "$MUSL/nonos-cc"; do
	[ -e "$f" ] || { echo "nonos_zig: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done

# The Zig pinned for this build machine (tools/nonos_zig/pins.py), whichever
# machine it builds for; a build machine with no pin is refused by name.
ZIG="$(cd "$ROOT/tools" && python3 -m nonos_zig "$ROOT/target/zig" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
"$ZIG" version >/dev/null

# The library, copied and patched with no fuzz: a release whose file moved
# under the patch stops the build.
rm -rf "$OUT/lib"
cp -R "$(dirname "$ZIG")/lib" "$OUT/lib"
for p in std-syscall.patch std-syscall-aarch64.patch; do
	patch -d "$OUT" -p1 -f -F 0 < "$HERE/$p" >/dev/null
done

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
	-e "s|@TARGET@|$ARCH-linux-musl|g" -e "s|@TRAP@|$TRAP|g" -e "s|@OBJDUMP@|llvm-objdump|g" \
	"$HERE/nonos-zig.in" > "$OUT/nonos-zig"
chmod +x "$OUT/nonos-zig"
echo "nonos_zig: $OUT/nonos-zig for $ARCH, zig $("$ZIG" version), C library $SYSROOT"
