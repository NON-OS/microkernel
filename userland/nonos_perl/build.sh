#!/usr/bin/env bash
# Build Perl 5 for NONOS: the pinned release (tools/nonos_perl) compiled by
# nonos-cc against the NONOS C library, with no change to its source.
#   userland/nonos_perl/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_perl) or aarch64
# (target/nonos_perl-aarch64); the C library for the same machine comes
# first: NONOS_MUSL (default target/nonos_musl, or target/nonos_musl-aarch64).
# A cross build: host.sh first builds the same release for the build
# machine (NONOS_PERL_HOST, default target/nonos_perl-host), whose
# Configure answers what config.sh says, and whose miniperl and
# generate_uudmap run the steps of the build that need a program.
# nonos-config.sh writes the config.sh of NONOS from it, and Configure -S
# writes config.h and the makefiles from that config.sh alone.
# Output: OUT/perl and OUT/miniperl, static PIEs, and OUT/build, the build
# tree with the library under lib/. Every object and archive of the build
# is refused if it traps into the kernel by itself, and each program is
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
	*) echo "nonos_perl: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_perl$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
JOBS="${JOBS:-2}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
for f in "$MUSL/sysroot/lib/libc.a" "$MUSL/nonos-cc"; do
	[ -e "$f" ] || { echo "nonos_perl: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done
MUSL="$(cd "$MUSL" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"

# Runs a step with its output in LOG, and on failure shows the end of it.
step() { # LOG COMMAND...
	local log="$1"; shift
	if ! "$@" > "$log" 2>&1; then
		echo "nonos_perl: failed: $*" >&2
		tail -n 40 "$log" >&2
		exit 1
	fi
}

PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_perl "$ROOT/target/perl" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
HOST="$(bash "$HERE/host.sh" "${NONOS_PERL_HOST:-$ROOT/target/nonos_perl-host}")"

B="$OUT/build"
rm -rf "$B" "$OUT/perl" "$OUT/miniperl" "$OUT/native"
cp -Rp "$PRISTINE" "$B"
bash "$HERE/nonos-config.sh" "$HOST" "$MUSL" "$ARCH" > "$B/config.sh"
cd "$B"
step "$OUT/configure.log" sh Configure -S
step "$OUT/depend.log" make depend
step "$OUT/make.log" make -f makefile -f "$HERE/nonos.mk" -j"$JOBS" nonos

# Every object and archive the build made, the static extensions among
# them, holds no trap of its own; then each program.
mapfile -t objs < <(find "$B" \( -name '*.o' -o -name '*.a' \) -type f | LC_ALL=C sort)
[ ${#objs[@]} -gt 0 ] || { echo "nonos_perl: the build made no object" >&2; exit 1; }
bash "$CHECK" objects "$ARCH" "${objs[@]}" > "$OUT/native"
bash "$CHECK" program "$ARCH" "$B/perl" "$MUSL" >> "$OUT/native"
bash "$CHECK" program "$ARCH" "$B/nonos-miniperl" "$MUSL" >> "$OUT/native"
cp "$B/perl" "$OUT/perl"
cp "$B/nonos-miniperl" "$OUT/miniperl"
echo "nonos_perl: $OUT/perl and miniperl for $ARCH, $(basename "$PRISTINE"), C library $MUSL/sysroot"
