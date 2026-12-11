#!/usr/bin/env bash
# Lua for NONOS, checked on the build machine:
#   userland/nonos_lua/test/run.sh [nonos_lua-out [arch]]
# arch is x86_64 (the default, target/nonos_lua) or aarch64
# (target/nonos_lua-aarch64); build.sh made the directory.
# For either machine: lua, luac and lua-test are static PIEs with relative
# relocations alone and every trap in the C library, none names dlopen, and
# trap.c, which traps by itself, is refused as an object and as a program.
# On x86_64, where this host runs the programs, the same source built for
# Linux (build.sh linux, on the stock C library of host-musl.sh, under
# NONOS_LUA_HOST, default target/nonos_lua-host) runs the official suite
# twice, all.lua in the portable mode (_U=true) and lua-test, each plain
# (the reference) and under the call probe (probe.sh); the runner itself is
# checked (suite/check.sh), package.loadlib must refuse, and all.lua must
# end with its final OK on the C library of this host. The results are
# kept in OUT/test. The probe predicts a booted run and is no evidence of
# one; nothing here runs a NONOS program (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" NM=nm ;;
	aarch64) SUFFIX="-aarch64" NM=llvm-nm ;;
	*) echo "nonos_lua test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_lua$SUFFIX}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_lua test: $*" >&2; exit 1; }
KEPT="$OUT/test"
rm -rf "$KEPT"
mkdir -p "$KEPT"

# The NONOS programs, as the loader takes them.
for p in lua luac lua-test; do
	bash "$HERE/../check-built.sh" "$OUT/$p" "$MUSL/sysroot" "$ARCH" > "$KEPT/$p.built" || fail "$p is refused"
	! "$NM" "$OUT/$p" | grep -qw 'dlopen\|dlsym' || fail "$p names the dynamic loader"
done
grep -q "dynamic libraries not enabled" "$OUT/lua" || fail "lua does not carry the refusal of package.loadlib"
traps="$(sed -n 's/.*, \([0-9]*\) functions trap.*/\1/p' "$KEPT/lua-test.built")"
# A program that traps by itself is refused, object and program.
"$MUSL/nonos-cc" -c -O2 -o "$WORK/trap.o" "$HERE/trap.c"
if bash "$HERE/../check-object.sh" "$ARCH" "$WORK/trap.o" 2> "$WORK/trap.log"; then fail "the object of trap.c was kept"; fi
grep -q "traps into the kernel itself in: main" "$WORK/trap.log" || fail "trap.o refused for another reason"
"$MUSL/nonos-cc" -o "$WORK/trap" "$WORK/trap.o"
if bash "$HERE/../check-built.sh" "$WORK/trap" "$MUSL/sysroot" "$ARCH" > "$WORK/trap.log" 2>&1; then fail "trap.c was kept as a program"; fi
grep -q "traps outside the NONOS C library: main" "$WORK/trap.log" || fail "the trap program refused for another reason"
nonos="NONOS lua, luac and lua-test static PIEs, $traps functions trap, all in the C library; trap.c refused"

if [ "$ARCH" != x86_64 ]; then
	echo "nonos_lua test $ARCH: host and probe not run: nothing here runs an $ARCH program; $nonos"
	exit 0
fi
HOST="${NONOS_LUA_HOST:-$ROOT/target/nonos_lua-host}"
LUA_HOST_CC="$("$HERE/host-musl.sh" "$HOST/musl")"
export LUA_HOST_CC
bash "$HERE/../build.sh" "$HOST/build" linux > /dev/null
bash "$HERE/../suite/check.sh" "$HOST/build" > "$KEPT/runner-check"
SRC="$(cd "$ROOT/tools" && python3 -m nonos_lua "$ROOT/target/lua" --cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
bash "$HERE/host.sh" "$HOST/build" "$WORK" "$KEPT" "$SRC"
echo "nonos_lua test x86_64: $(cat "$KEPT/summary"); $nonos"
