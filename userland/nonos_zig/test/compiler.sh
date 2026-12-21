#!/usr/bin/env bash
# The NONOS Zig compiler, checked on the build machine:
#   userland/nonos_zig/test/compiler.sh [compiler-out]
# compiler-out is what compiler.sh made (default target/nonos_zig-compiler).
# Nothing here runs the NONOS program
# itself, which needs a booted image; the same source with the same options
# (compiler-out/source) is built for this host instead, and that compiler,
# with the library and C library of compiler-out:
#   - prints its version and keeps the commands compiler-dev.patch adds;
#   - builds std_libc.zig for this host with the stock library, and that
#     program prints std_libc.expected: its own backend makes code that runs;
#   - builds std_libc.zig for NONOS into a program tools/nonos-native-check
#     takes: a static PIE, relative relocations alone, every trap in a
#     function of the NONOS C library;
#   - refuses a program not linked with the C library, whose patched calls
#     reach nothing.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_zig-compiler}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
fail() { echo "nonos_zig compiler test: $*" >&2; exit 1; }
[ -f "$OUT/source/config.zig" ] || fail "no $OUT/source: run compiler.sh first"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
ZIG="$(cd "$ROOT/tools" && python3 -m nonos_zig "$ROOT/target/zig" --cache "$CACHE")"
STOCK="$(cd "$ROOT/tools" && python3 -m nonos_zig "$ROOT/target/zig" --cache "$CACHE" --source)"
export ZIG_GLOBAL_CACHE_DIR="$WORK/cache" ZIG_LOCAL_CACHE_DIR="$WORK/cache"

"$ZIG" build-exe -target x86_64-linux-musl -O ReleaseSmall --name zig -femit-bin="$WORK/zig" \
	--dep build_options "-Mroot=$OUT/source/src/main.zig" "-Mbuild_options=$OUT/source/config.zig"
# The commands read the library of compiler-out, as on NONOS.
export ZIG_LIB_DIR="$OUT/lib/zig"
version="$("$WORK/zig" version)"
[ "$version" = "$("$ZIG" version)" ] || fail "version $version, not that of the pinned release"
for cmd in env zen help; do
	"$WORK/zig" "$cmd" > /dev/null || fail "zig $cmd failed"
done
printf 'const a = 1;\n' > "$WORK/tidy.zig"
printf 'const a=1;\n' > "$WORK/untidy.zig"
"$WORK/zig" fmt --check "$WORK/tidy.zig" || fail "zig fmt refused a formatted file"
! "$WORK/zig" fmt --check "$WORK/untidy.zig" > /dev/null || fail "zig fmt took an unformatted file"

"$WORK/zig" build-exe --zig-lib-dir "$STOCK" -target x86_64-linux-musl -O ReleaseSafe \
	"$HERE/std_libc.zig" -femit-bin="$WORK/host"
"$WORK/host" > "$WORK/host.out" || fail "std_libc built by this compiler failed on the host"
diff -u "$HERE/std_libc.expected" "$WORK/host.out" || fail "std_libc built by this compiler: output differs"

export ZIG_LIBC="$OUT/libc/libc.txt"
nonos=(build-exe -target x86_64-linux-musl -fPIE -O ReleaseSmall "$HERE/std_libc.zig")
"$WORK/zig" "${nonos[@]}" -lc -femit-bin="$WORK/nonos"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$WORK/nonos" "$MUSL" > "$WORK/check.out" 2>&1 ||
	{ cat "$WORK/check.out" >&2; fail "std_libc for NONOS refused by the native check"; }
if "$WORK/zig" "${nonos[@]}" -femit-bin="$WORK/bare" 2> "$WORK/bare.log"; then
	fail "a program with no C library was linked"
fi
grep -q "undefined symbol: __nonos_syscall" "$WORK/bare.log" ||
	{ cat "$WORK/bare.log" >&2; fail "the program with no C library was refused for another reason"; }
echo "nonos_zig compiler test: zig $version, fmt and the commands kept; std_libc runs on the host;" \
	"for NONOS a static PIE the native check takes; no C library refused"
