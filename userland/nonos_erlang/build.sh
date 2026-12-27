#!/usr/bin/env bash
# Build the BEAM emulator of Erlang/OTP for NONOS: the pinned release
# (tools/nonos_erlang) compiled by nonos-cc against the NONOS C library.
#   userland/nonos_erlang/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_erlang) or aarch64
# (target/nonos_erlang-aarch64); the C library for the same machine comes
# first: NONOS_MUSL (default target/nonos_musl, or target/nonos_musl-aarch64).
# A cross build: prepare.sh copies the tree and applies forker.patch,
# configure runs on the build machine with --host, the arguments of
# configure.args and the answers of config.nonos, and only erts/lib_src
# and erts/emulator are made, the emu flavor with no JIT: no erl_child_setup, epmd, heart,
# inet_gethost, run_erl or erlexec, whose work is to start or serve other
# processes or to reach other nodes. The beam files are not compiled here:
# they are machine independent and host.sh makes them with the same release.
# Output: OUT/beam, the emulator, a static PIE, and OUT/build, the build
# tree suite/ links erlang-test in. Every object and archive of the
# emulator is refused if one traps into the kernel by itself, and beam is
# kept only as a static PIE with relative relocations alone whose every
# trap is a function of the NONOS C library (tools/nonos-native-check);
# what that check printed is kept in OUT/native.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_erlang: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_erlang$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
JOBS="${JOBS:-2}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
for f in "$MUSL/sysroot/lib/libc.a" "$MUSL/nonos-cc"; do
	[ -e "$f" ] || { echo "nonos_erlang: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done
MUSL="$(cd "$MUSL" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"

# Runs a step with its output in LOG, and on failure shows the end of it.
step() { # LOG COMMAND...
	local log="$1"; shift
	if ! "$@" > "$log" 2>&1; then
		echo "nonos_erlang: failed: $*" >&2
		tail -n 40 "$log" >&2
		case " $* " in *configure*) config_log . ;; esac
		exit 1
	fi
}

# What autoconf tried last before it stopped: the newest config.log under DIR,
# up to the dump of its variables, which closes it and says nothing of why.
config_log() { # DIR
	local f
	f="$(find "$1" -maxdepth 3 -name config.log -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
	[ -n "$f" ] || return 0
	echo "--- $f" >&2
	sed -n '/^## Cache variables/q;p' "$f" | tail -n 40 >&2
}

PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_erlang "$ROOT/target/erlang" --cache "$CACHE")"
B="$OUT/build"
rm -rf "$OUT/beam" "$OUT/native"
bash "$HERE/prepare.sh" "$PRISTINE" "$B"
mapfile -t args < <(grep -hv '^#' "$HERE/configure.args" "$HERE/config.nonos")
cd "$B"
# Every tool named: configure would otherwise look for the ones prefixed
# with the triple, which no toolchain here provides. -lm, -lpthread and
# -ldl are the empty archives of the NONOS C library.
step "$OUT/configure.log" env ERL_TOP="$B" ./configure --host="$ARCH-unknown-linux-musl" \
	--build="$(uname -m)-pc-linux-gnu" CC="$MUSL/nonos-cc" CXX=false LD="$MUSL/nonos-cc" \
	AR=llvm-ar RANLIB=llvm-ranlib NM=llvm-nm STRIP=llvm-strip OBJDUMP=llvm-objdump \
	CC_FOR_BUILD=clang LDFLAGS="-L$MUSL/sysroot/lib" "${args[@]}"
# The emulator alone, as make emulator of the release makes it but for the
# programs beside it. The cross build runs escript of the build machine,
# and yielding_c_fun built for it: both from the Erlang of host.sh.
HB="$(bash "$HERE/host.sh" "${HOST:-$ROOT/target/erlang-host}")"
TARGET="$ARCH-unknown-linux-musl"
YCF="$(ls "$HB"/erts/lib_src/yielding_c_fun/bin/*-linux-musl/yielding_c_fun)"
export PATH="$HB/bin:$PATH" ERL_TOP="$B"
step "$OUT/lib_src.log" make -C erts/lib_src -j"$JOBS" opt TARGET="$TARGET"
step "$OUT/make.log" make -C erts/emulator -j"$JOBS" opt FLAVOR=emu TARGET="$TARGET" \
	YCF_EXECUTABLE_PATH="$YCF"
# The machine of the build, which suite/build.sh holds a link for.
echo "$ARCH" > "$B/.nonos-arch"

# Every object and archive of the emulator, its libraries among them,
# holds no trap of its own; then the program.
mapfile -t objs < <(find "$B/erts/emulator" "$B/erts/lib_src" "$B/erts/lib" \( -name '*.o' -o -name '*.a' \) \
	-type f -path "*$TARGET*" | LC_ALL=C sort)
[ ${#objs[@]} -gt 0 ] || { echo "nonos_erlang: the build made no object" >&2; exit 1; }
bash "$CHECK" objects "$ARCH" "${objs[@]}" > "$OUT/native"
BEAM="$B/bin/$TARGET/beam.smp"
bash "$CHECK" program "$ARCH" "$BEAM" "$MUSL" --pins "$B/beam.pins" >> "$OUT/native"
llvm-strip -o "$OUT/beam" "$BEAM"
bash "$CHECK" pins "$ARCH" "$OUT/beam" "$B/beam.pins" >> "$OUT/native"
echo "nonos_erlang: $OUT/beam for $ARCH, $(basename "$PRISTINE"), C library $MUSL/sysroot"
