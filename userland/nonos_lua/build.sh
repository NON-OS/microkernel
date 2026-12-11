#!/usr/bin/env bash
# Build Lua for NONOS: the pinned release (tools/nonos_lua) compiled by
# nonos-cc against the NONOS C library, with no change to its source.
#   userland/nonos_lua/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_lua) or aarch64
# (target/nonos_lua-aarch64); the C library for the same machine comes
# first: NONOS_MUSL (default target/nonos_musl, or target/nonos_musl-aarch64).
# Output: OUT/lua, OUT/luac and OUT/lua-test, the interpreter with the
# official test suite carried inside (suite/). Every object is refused if it
# traps into the kernel by itself (check-object.sh), and each program is
# kept only as a static PIE with relative relocations alone whose every
# trap is in the C library (check-built.sh).
# arch linux builds the same three for this host with the compiler
# LUA_HOST_CC names (test/host-musl.sh makes one), unchecked: the reference.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64|linux) SUFFIX="-$ARCH" ;;
	*) echo "nonos_lua: no port for $ARCH (x86_64, aarch64; linux for the reference)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_lua$SUFFIX}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
if [ "$ARCH" = linux ]; then
	CC="${LUA_HOST_CC:?nonos_lua: LUA_HOST_CC names the compiler of the reference build}"
else
	MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
	SYSROOT="$MUSL/sysroot"
	CC="$MUSL/nonos-cc"
	for f in "$SYSROOT/lib/libc.a" "$CC"; do
		[ -e "$f" ] || { echo "nonos_lua: $f missing: build userland/nonos_musl first" >&2; exit 1; }
	done
fi

CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
SRC="$(cd "$ROOT/tools" && python3 -m nonos_lua "$ROOT/target/lua" --cache "$CACHE")"
TESTS="$(cd "$ROOT/tools" && python3 -m nonos_lua "$ROOT/target/lua" --cache "$CACHE" --tests)"

# The case list names exactly the files all.lua names: a release whose
# all.lua runs other files stops the build.
named="$(grep -o "['\"][a-z0-9]*\.lua['\"]" "$TESTS/all.lua" | tr -d "'\"" | sort -u)"
listed="$(awk '$1 == "run" || $1 == "skip" {print $2}' "$HERE/suite/cases.txt" | sort -u)"
[ "$named" = "$listed" ] || {
	echo "nonos_lua: suite/cases.txt and all.lua name other files:" >&2
	diff <(echo "$named") <(echo "$listed") >&2 || true
	exit 1
}

# The suite as the runner carries it: every file of the release directory,
# the driver and the case list.
rm -rf "$OUT/obj" "$OUT/suite"
mkdir -p "$OUT/obj" "$OUT/suite"
cp "$TESTS"/*.lua "$HERE/suite/driver.lua" "$HERE/suite/cases.txt" "$OUT/suite/"
(cd "$ROOT/tools" && python3 -m nonos_lua.embed "$OUT/suite") > "$OUT/obj/suite_data.c"

# -DLUA_USE_POSIX and not LUA_USE_LINUX: no LUA_USE_DLOPEN, so loadlib.c
# has no dlopen and package.loadlib says that dynamic libraries are not
# enabled. NONOS has no dynamic loader.
FLAGS=(-O2 -std=gnu99 -Wall -Wextra -DLUA_USE_POSIX)
for c in "$SRC"/*.c; do
	"$CC" -c "${FLAGS[@]}" -o "$OUT/obj/$(basename "${c%.c}").o" "$c"
done
"$CC" -c -O2 -std=gnu11 -Wall -Wextra -Werror -I "$SRC" -I "$HERE/suite" -o "$OUT/obj/runner.o" "$HERE/suite/runner.c"
"$CC" -c -O2 -I "$HERE/suite" -o "$OUT/obj/suite_data.o" "$OUT/obj/suite_data.c"
[ "$ARCH" = linux ] || bash "$HERE/check-object.sh" "$ARCH" "$OUT"/obj/*.o

rm -f "$OUT/liblua.a"
lib=()
for o in "$OUT"/obj/*.o; do
	case "$(basename "$o")" in lua.o|luac.o|runner.o|suite_data.o) ;; *) lib+=("$o") ;; esac
done
llvm-ar rc "$OUT/liblua.a" "${lib[@]}"
link() { # NAME OBJECTS...
	local name="$1"
	shift
	rm -f "$OUT/$name"
	"$CC" -o "$OUT/$name.unchecked" "$@" "$OUT/liblua.a"
	[ "$ARCH" = linux ] || bash "$HERE/check-built.sh" "$OUT/$name.unchecked" "$SYSROOT" "$ARCH"
	mv "$OUT/$name.unchecked" "$OUT/$name"
}
link lua "$OUT/obj/lua.o"
link luac "$OUT/obj/luac.o"
link lua-test "$OUT/obj/runner.o" "$OUT/obj/suite_data.o"
echo "nonos_lua: $OUT/lua, luac and lua-test for $ARCH, Lua $(basename "$(dirname "$SRC")" | sed 's/^lua-//')"
