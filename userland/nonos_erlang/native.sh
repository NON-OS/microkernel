#!/usr/bin/env bash
# The Erlang toolchain that runs on NONOS itself, from what build.sh made:
#   userland/nonos_erlang/native.sh [out-dir [arch]]
# arch is x86_64 (the default, target/nonos_erlang) or aarch64
# (target/nonos_erlang-aarch64). erl is the emulator of build.sh linked
# with native/erl.c in the place of erl_main.c (native/erl.mk), so it
# starts as `erl ARGS` does with no erlexec; the beam files of kernel,
# stdlib and compiler come from the Erlang of host.sh (HOST, default
# target/erlang-host), stripped of their debug information and
# documentation, so modules are compiled and run on NONOS (native.md).
# Output, whole on its own, under OUT/toolchain:
#   bin/erl                 the emulator, a static PIE, stripped
#   bin/start_clean.boot    the boot file
#   lib/APP/ebin            kernel, stdlib and compiler
#   inetrc                  names from the hosts file alone (suite/inetrc)
#   sizes.txt               the bytes of each, as native.md records them
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_erlang native: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_erlang$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
fail() { echo "nonos_erlang native: $*" >&2; exit 1; }
[ "$(cat "$OUT/build/.nonos-arch" 2>/dev/null)" = "$ARCH" ] ||
	fail "$OUT is not an emulator build for $ARCH: run userland/nonos_erlang/build.sh first"
HB="$(bash "$HERE/host.sh" "${HOST:-$ROOT/target/erlang-host}")"
T="$OUT/toolchain" W="$OUT/native-link"
rm -rf "$T" "$W"
mkdir -p "$T/bin" "$W"

TARGET="$ARCH-unknown-linux-musl"
make -C "$OUT/build/erts/emulator" -f "$TARGET/Makefile" -f "$HERE/native/erl.mk" TYPE=opt FLAVOR=emu \
	TARGET="$TARGET" ERL_TOP="$OUT/build" ERL_NATIVE_DIR="$W" "$W/erl" > "$W/make.log" 2>&1 ||
	{ tail -n 30 "$W/make.log" >&2; fail "erl did not link"; }
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$W/erl" "$MUSL" > "$W/native" ||
	fail "erl is refused: it is not a program of the NONOS C library alone"
llvm-strip -o "$T/bin/erl" "$W/erl"
bound=$((16 << 20))
size="$(stat -c %s "$T/bin/erl")"
[ "$size" -le "$bound" ] || fail "bin/erl is $size bytes, over the $bound of an image"

for app in kernel stdlib compiler; do
	mkdir -p "$T/lib/$app/ebin"
	cp "$HB/lib/$app/ebin"/*.beam "$HB/lib/$app/ebin"/*.app "$T/lib/$app/ebin/"
done
cp "$HB/bin/start_clean.boot" "$T/bin/"
cp "$HERE/suite/inetrc" "$T/inetrc"
PATH="$HB/bin:$PATH" erl -noshell -eval \
	'{ok, _} = beam_lib:strip_files(filelib:wildcard("'"$T"'/lib/*/ebin/*.beam")), halt().'

{
	echo "bin/erl $size"
	echo "lib $(du -sb "$T/lib" | cut -f1)"
	echo "total $(du -sb "$T/bin" "$T/lib" "$T/inetrc" | awk '{n += $1} END {print n}')"
} > "$T/sizes.txt"
echo "nonos_erlang native: $T for $ARCH; $(tr '\n' ';' < "$T/sizes.txt")"
