#!/usr/bin/env bash
# The Zig toolchain for NONOS, checked on the build machine:
#   userland/nonos_zig/test/run.sh [nonos_zig-out [arch]]
# arch is x86_64 (the default, target/nonos_zig) or aarch64
# (target/nonos_zig-aarch64). On x86_64, the build machine, std_libc.zig
# built by the pinned Zig for this Linux host prints std_libc.expected, and
# again with the patched library over only the calls the NONOS C library
# answers (probe.sh); nothing here runs an aarch64 program, so for aarch64
# those two are not run. For either machine nonos-zig builds the same file
# for NONOS into a static PIE with only relative relocations, whose every
# trap into the kernel is in a function of the NONOS C library or its start
# files; trap.zig, which traps by itself, is refused. Running the NONOS
# program needs a booted image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" REL=R_X86_64_ TRAP=syscall DIS=objdump NM=nm ;;
	aarch64) SUFFIX="-aarch64" REL=R_AARCH64_ TRAP=svc DIS=llvm-objdump NM=llvm-nm ;;
	*) echo "nonos_zig test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_zig$SUFFIX}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_zig test: $*" >&2; exit 1; }
ZIG="$(sed -n 's/^"\(.*\/zig\)" build-obj.*/\1/p' "$OUT/nonos-zig")"
[ -x "$ZIG" ] || fail "no zig named in $OUT/nonos-zig"
grep -q -- "-target $ARCH-linux-musl" "$OUT/nonos-zig" || fail "$OUT/nonos-zig builds for another machine"

host="host and probe not run: nothing here runs an $ARCH program"
if [ "$ARCH" = x86_64 ]; then
	# The program itself, on this host with the stock library and C library.
	export ZIG_GLOBAL_CACHE_DIR="$OUT/cache" ZIG_LOCAL_CACHE_DIR="$OUT/cache"
	"$ZIG" run -lc "$HERE/std_libc.zig" > "$WORK/host.out" || fail "std_libc failed on the host"
	diff -u "$HERE/std_libc.expected" "$WORK/host.out" || fail "host output differs"
	# The same file with the patched library, every call it makes answered
	# only where the NONOS C library has a case for it: same output, none left.
	bash "$HERE/probe.sh" "$OUT" "$HERE/std_libc.zig" "$WORK" > "$WORK/probe.out" || fail "probe failed"
	diff -u "$HERE/std_libc.expected" "$WORK/probe.out" || fail "probe output differs"
	[ ! -s "$WORK/unanswered" ] || fail "calls the NONOS C library does not answer: $(cat "$WORK/unanswered")"
	host="host 4/4; probe 4/4, every call answered"
fi

# The same file for NONOS.
"$OUT/nonos-zig" "$HERE/std_libc.zig" -o "$WORK/zig-std"
readelf -h "$WORK/zig-std" | grep -q 'DYN (Position-Independent' || fail "not a PIE"
readelf -h "$WORK/zig-std" | grep -q "Machine:.*$([ "$ARCH" = aarch64 ] && echo AArch64 || echo X86-64)" ||
	fail "built for another machine"
! readelf -l "$WORK/zig-std" | grep -q INTERP || fail "names a dynamic loader"
others="$(readelf -rW "$WORK/zig-std" | awk -v rel="$REL" 'index($3, rel) == 1 && $3 != rel "RELATIVE"')"
[ -z "$others" ] || fail "relocations other than relative: $others"
"$NM" --defined-only "$MUSL/sysroot/lib/libc.a" "$MUSL"/sysroot/lib/crt[1in].o 2>/dev/null |
	awk 'NF == 3 {print $3}' | sort -u > "$WORK/libc.syms"
"$DIS" -d "$WORK/zig-std" | awk -v trap="$TRAP" '/>:$/ {f = $2; gsub(/[<>:]/, "", f)} $0 ~ "\t" trap {print f}' |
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
echo "nonos_zig test $ARCH: $host; NONOS static PIE, $(wc -l < "$WORK/trapping") functions trap, all in the C library; trap.zig refused"
