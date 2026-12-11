#!/usr/bin/env bash
# The Zig toolchain for NONOS, checked on the build machine:
#   userland/nonos_zig/test/run.sh [nonos_zig-out]  (default target/nonos_zig)
# std_libc.zig, built by the pinned Zig for this Linux host, prints
# std_libc.expected, and again with the patched library over only the
# calls the NONOS C library answers (probe.sh); nonos-zig builds the same file for NONOS into a static
# PIE with only relative relocations, whose every trap into the kernel is in
# a function of the NONOS C library or its start files; trap.zig, which traps by itself, is
# refused. Running the NONOS program needs a booted image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_zig}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_zig test: $*" >&2; exit 1; }
ZIG="$(sed -n 's/^"\(.*\/zig\)" build-obj.*/\1/p' "$OUT/nonos-zig")"
[ -x "$ZIG" ] || fail "no zig named in $OUT/nonos-zig"

# The program itself, on this host with the stock library and C library.
export ZIG_GLOBAL_CACHE_DIR="$OUT/cache" ZIG_LOCAL_CACHE_DIR="$OUT/cache"
"$ZIG" run -lc "$HERE/std_libc.zig" > "$WORK/host.out" || fail "std_libc failed on the host"
diff -u "$HERE/std_libc.expected" "$WORK/host.out" || fail "host output differs"

# The same file with the patched library, every call it makes answered
# only where the NONOS C library has a case for it: same output, none left.
"$HERE/probe.sh" "$OUT" "$HERE/std_libc.zig" "$WORK" > "$WORK/probe.out" || fail "probe failed"
diff -u "$HERE/std_libc.expected" "$WORK/probe.out" || fail "probe output differs"
[ ! -s "$WORK/unanswered" ] || fail "calls the NONOS C library does not answer: $(cat "$WORK/unanswered")"

# The same file for NONOS.
"$OUT/nonos-zig" "$HERE/std_libc.zig" -o "$WORK/zig-std"
readelf -h "$WORK/zig-std" | grep -q 'DYN (Position-Independent' || fail "not a PIE"
! readelf -l "$WORK/zig-std" | grep -q INTERP || fail "names a dynamic loader"
others="$(readelf -rW "$WORK/zig-std" | awk '$3 ~ /^R_X86_64_/ && $3 != "R_X86_64_RELATIVE"')"
[ -z "$others" ] || fail "relocations other than relative: $others"
nm --defined-only "$MUSL/sysroot/lib/libc.a" "$MUSL"/sysroot/lib/crt[1in].o 2>/dev/null | awk 'NF == 3 {print $3}' | sort -u > "$WORK/libc.syms"
objdump -d "$WORK/zig-std" | awk '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} /\tsyscall/ {print f}' |
	sort -u > "$WORK/trapping"
[ -s "$WORK/trapping" ] || fail "no trap at all: the C library is not linked"
outside="$(comm -23 "$WORK/trapping" "$WORK/libc.syms")"
[ -z "$outside" ] || fail "traps outside the NONOS C library: $outside"

# A program that traps by itself is refused.
if "$OUT/nonos-zig" "$HERE/trap.zig" -o "$WORK/trap" 2> "$WORK/trap.log"; then
	fail "trap.zig was linked"
fi
grep -q "traps into the kernel itself" "$WORK/trap.log" || { cat "$WORK/trap.log" >&2; fail "trap.zig refused for another reason"; }
[ ! -e "$WORK/trap" ] || fail "trap.zig left a program"
echo "nonos_zig test: host 4/4; probe 4/4, every call answered; NONOS static PIE, $(wc -l < "$WORK/trapping") functions trap, all in the C library; trap.zig refused"
