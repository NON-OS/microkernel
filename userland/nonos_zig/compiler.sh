#!/usr/bin/env bash
# The Zig compiler as a NONOS program, built from the pinned source release:
#   userland/nonos_zig/compiler.sh [out-dir]   (default target/nonos_zig-compiler)
# nonos-zig comes first (NONOS_ZIG, default target/nonos_zig, as build.sh
# makes it), and the NONOS C library under it (NONOS_MUSL).
#
# The compiler is built with no LLVM: its own x86_64 backend and its own ELF
# linker (the dev environment x86_64-linux of src/dev.zig, with the commands
# compiler-dev.patch adds), so the program fits the 16 MiB bound of an image
# (ELF_MAX, src/syscall/microkernel/capsule_load/bounds.rs). x86_64 only: the
# aarch64 backend of the release used up 15 GB compiling test/std_libc.zig.
# Output, whole on its own:
#   OUT/bin/zig            the compiler, stripped
#   OUT/lib/zig            the library it compiles with: std patched as
#                          build.sh patches it, compiler_rt, ubsan_rt, c and
#                          the test runner, nothing a NONOS build never reads
#   OUT/libc               the NONOS C library as Zig links it (libc-layout.sh)
#   OUT/sizes.txt          the bytes of each, as README.md records them
#   OUT/source             the patched source and options it was built
#                          from, which test/compiler.sh builds for this host
# OUT/libc/libc.txt names OUT itself; a copy moved elsewhere names its place.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/target/nonos_zig-compiler}"
NZ="${NONOS_ZIG:-$ROOT/target/nonos_zig}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
[ -x "$NZ/nonos-zig" ] || { echo "nonos_zig compiler: no $NZ/nonos-zig: run build.sh first" >&2; exit 1; }
grep -q -- "-target x86_64-linux-musl" "$NZ/nonos-zig" ||
	{ echo "nonos_zig compiler: $NZ/nonos-zig builds for another machine" >&2; exit 1; }
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
LIB="$(cd "$ROOT/tools" && python3 -m nonos_zig "$ROOT/target/zig" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" --source)"
SRC="$(dirname "$LIB")"
SOURCE="$OUT/source"
rm -rf "$SOURCE" "$OUT/bin" "$OUT/lib"
mkdir -p "$SOURCE" "$OUT/bin" "$OUT/lib/zig/compiler"

# The compiler source, patched with no fuzz: a release whose file moved
# under the patch stops the build.
cp -R "$SRC/src" "$SOURCE/src"
patch -d "$SOURCE" -p1 -f -F 0 < "$HERE/compiler-dev.patch" >/dev/null
# The options build.zig would give it, for a compiler with no LLVM.
version="$(cd "$ROOT/tools" && python3 -c 'from nonos_zig import pins; print(pins.VERSION)')"
cat > "$SOURCE/config.zig" <<EOF
pub const mem_leak_frames: u32 = 0;
pub const have_llvm = false;
pub const llvm_has_m68k = false;
pub const llvm_has_csky = false;
pub const llvm_has_arc = false;
pub const llvm_has_xtensa = false;
pub const version: [:0]const u8 = "$version";
pub const semver = @import("std").SemanticVersion.parse(version) catch unreachable;
pub const enable_debug_extensions = false;
pub const enable_logging = false;
pub const enable_link_snapshots = false;
pub const enable_tracy = false;
pub const value_tracing = false;
pub const skip_non_native = false;
pub const debug_gpa = false;
pub const dev = .@"x86_64-linux";
pub const io_mode: enum { threaded, evented } = .threaded;
pub const value_interpret_mode = .direct;
EOF
# nonos-zig takes the last module as its FILE: the root module and its
# dependency on the options are named before it.
NONOS_ZIG_OPT=ReleaseSmall "$NZ/nonos-zig" "-Mbuild_options=$SOURCE/config.zig" -o "$SOURCE/zig" \
	--name zig --dep build_options "-Mroot=$SOURCE/src/main.zig"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$SOURCE/zig" "$MUSL"
llvm-strip -o "$OUT/bin/zig" "$SOURCE/zig"

# The library a NONOS build reads, from the one nonos-zig compiles with.
for part in std compiler_rt compiler_rt.zig ubsan_rt.zig c c.zig; do
	cp -R "$NZ/lib/$part" "$OUT/lib/zig/$part"
done
cp "$NZ/lib/compiler/test_runner.zig" "$OUT/lib/zig/compiler/"
bash "$HERE/libc-layout.sh" "$OUT/libc" "$MUSL/sysroot"
rm -f "$SOURCE/zig" "$SOURCE/zig.o"

bound=$((16 << 20))
bin="$(stat -c %s "$OUT/bin/zig")"
[ "$bin" -le "$bound" ] || { echo "nonos_zig compiler: bin/zig is $bin bytes, over the $bound of an image" >&2; exit 1; }
{
	echo "bin/zig $bin"
	echo "lib/zig $(du -sb "$OUT/lib/zig" | cut -f1)"
	echo "libc $(du -sb "$OUT/libc" | cut -f1)"
	echo "total $(du -sb "$OUT/bin" "$OUT/lib" "$OUT/libc" | awk '{n += $1} END {print n}')"
} > "$OUT/sizes.txt"
echo "nonos_zig compiler: $OUT/bin/zig, zig $version; $(tr '\n' ';' < "$OUT/sizes.txt")"
