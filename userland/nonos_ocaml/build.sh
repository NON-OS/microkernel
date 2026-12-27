#!/usr/bin/env bash
# Build OCaml for NONOS: the pinned release (tools/nonos_ocaml) as a cross
# compiler that runs on the build machine and makes NONOS programs over the
# NONOS C library, with no change to its source.
#   userland/nonos_ocaml/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_ocaml) or aarch64
# (target/nonos_ocaml-aarch64); the C library for the same machine comes
# first: NONOS_MUSL (default target/nonos_musl, or target/nonos_musl-aarch64).
# host.sh first builds the same release for the build machine
# (NONOS_OCAML_HOST, default target/nonos_ocaml-host), which builds the
# cross compiler: configure --target with the arguments of configure.args,
# nonos-cc as the C compiler and the assembler of the target, then
# `make crossopt` and `make installcross` of the release (Makefile.cross).
# Output: OUT/cross, the cross compiler (bin/ocamlopt.opt, bin/ocamlc.opt)
# and the libraries of the target under lib/ocaml; OUT/ocamlrun, the
# bytecode interpreter, and OUT/hello, a program of hello.ml made by the
# cross ocamlopt, both NONOS programs. Every object and archive under
# OUT/cross/lib is refused if one traps into the kernel by itself, and each
# program is kept only as a static PIE with relative relocations alone
# whose every trap is a function of the NONOS C library
# (tools/nonos-native-check); what that check printed is in OUT/native.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_ocaml: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_ocaml$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
JOBS="${JOBS:-2}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
for f in "$MUSL/sysroot/lib/libc.a" "$MUSL/nonos-cc"; do
	[ -e "$f" ] || { echo "nonos_ocaml: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done
MUSL="$(cd "$MUSL" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"

# Runs a step with its output in LOG, and on failure shows the end of it.
step() { # LOG COMMAND...
	local log="$1"; shift
	if ! "$@" > "$log" 2>&1; then
		echo "nonos_ocaml: failed: $*" >&2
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

PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_ocaml "$ROOT/target/ocaml" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
HOST="$(bash "$HERE/host.sh" "${NONOS_OCAML_HOST:-$ROOT/target/nonos_ocaml-host}")"
# The compiler of the build machine, and no other ocaml, first in PATH.
export PATH="$HOST/bin:$PATH"
CC="$MUSL/nonos-cc"
B="$OUT/build" X="$OUT/cross"
rm -rf "$B" "$X" "$OUT/ocamlrun" "$OUT/hello" "$OUT/native"
cp -Rp "$PRISTINE" "$B"
mapfile -t args < <(grep -v '^#' "$HERE/configure.args")
cd "$B"
# Every tool named: configure would otherwise look for the ones prefixed
# with the triple, which no toolchain here provides. AS assembles what
# ocamlopt writes, which includes no header: clang for the target alone.
step "$OUT/configure.log" ./configure --prefix="$X" --build=x86_64-pc-linux-gnu \
	--target="$ARCH-unknown-linux-musl" CC="$CC" AS="clang --target=$ARCH-unknown-linux-musl -c" ASPP="$CC -c" \
	AR=llvm-ar RANLIB=llvm-ranlib NM=llvm-nm STRIP=llvm-strip LD=ld.lld "${args[@]}"
step "$OUT/make.log" make crossopt -j"$JOBS"
step "$OUT/install.log" make installcross
echo "$ARCH" > "$X/.nonos-arch"

# Every object and archive of the target the install holds traps by none
# of its own; then each program. Left out: the empty files installcross
# writes only to keep `make install` going (compiler-libs/topstart.o), and
# the three objects of the build machine it installs, as the cross
# compiler was linked from them: the drivers compiler-libs/main.o and
# optmain.o, and profiling/profiling.o of ocamlcp and ocamloptp, which is
# why ocamloptp makes no NONOS program.
BUILD_OBJS="compiler-libs/main.o compiler-libs/optmain.o profiling/profiling.o"
mapfile -t objs < <(find "$X/lib" \( -name '*.o' -o -name '*.a' \) -type f ! -empty | LC_ALL=C sort |
	grep -vxF "$(printf "$X/lib/ocaml/%s\n" $BUILD_OBJS)")
[ ${#objs[@]} -gt 0 ] || { echo "nonos_ocaml: the install holds no object" >&2; exit 1; }
bash "$CHECK" objects "$ARCH" "${objs[@]}" > "$OUT/native"
# A copy is compiled, so that hello.cmi, .cmx and .o stay out of the tree.
cp "$HERE/hello.ml" "$OUT/hello.ml"
"$X/bin/ocamlopt.opt" -o "$OUT/hello" "$OUT/hello.ml" > "$OUT/hello.log" 2>&1 ||
	{ cat "$OUT/hello.log" >&2; exit 1; }
cp "$B/runtime/ocamlrun" "$OUT/ocamlrun"
for p in ocamlrun hello; do
	bash "$CHECK" program "$ARCH" "$OUT/$p" "$MUSL" >> "$OUT/native"
done
echo "nonos_ocaml: $X, $OUT/ocamlrun and $OUT/hello for $ARCH, $(basename "$PRISTINE"), C library $MUSL/sysroot"
