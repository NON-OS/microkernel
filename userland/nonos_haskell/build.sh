#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Build GHC for NONOS: the pinned release (tools/nonos_haskell) as a cross
# compiler that runs on the build machine and makes NONOS programs over the
# NONOS C library, with no change to its source.
#   bash userland/nonos_haskell/build.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_haskell); the C library
# comes first: NONOS_MUSL (default target/nonos_musl). prepare.sh makes the
# configured tree OUT/build; hadrian (JOBS, default 2) builds there, with
# the flavour quick, static libraries alone, the native bignum and the
# settings of hadrian.settings, the stage 1 compiler (a program of the
# build machine, _build/ghc-stage1) and, by it, the runtime in its plain
# and threaded ways and the libraries LIBS names, for NONOS. Every object
# and archive of the target under _build/stage1/lib and the runtime build
# is refused if one traps into the kernel by itself (tools/nonos-native-
# check objects) or holds a section symbol on no section (sections.sh);
# hello.hs is linked with each runtime, -fPIC -pie, and each program kept
# only as a static PIE with relative relocations alone whose
# every trap is a function of the NONOS C library. Output: OUT/ghc, the
# compiler to call; OUT/hello and OUT/hello-threaded; OUT/native, what the
# checks printed.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
OUT="${1:-$ROOT/target/nonos_haskell}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
JOBS="${JOBS:-2}"
FLAVOUR="quick+no_dynamic_libs+native_bignum+no_profiled_libs"
# The libraries a test of haskell-test may import, and what they need.
LIBS="rts ghc-prim ghc-bignum ghc-internal base array containers deepseq stm transformers"
fail() { echo "nonos_haskell: $*" >&2; exit 1; }
B="$(NONOS_MUSL="$MUSL" bash "$HERE/prepare.sh" "$OUT" "$ARCH")"
hadrian() { # TARGET...
	(cd "$B" && nice -n 10 hadrian/bootstrap/_build/bin/hadrian -j"$JOBS" --flavour="$FLAVOUR" \
		--docs=none "$@") >> "$OUT/hadrian-build.log" 2>&1 ||
		{ tail -n 40 "$OUT/hadrian-build.log" >&2; fail "hadrian did not build $*"; }
}
: > "$OUT/hadrian-build.log"
# base is configured against the inplace package database of stage 1, and
# hadrian installs ghc-internal into the library database without
# registering it there first ("missing or private dependencies:
# ghc-internal"): that registration is built on its own, before base. Its
# version is @ProjectVersionForLib@.0 (ghc-internal.cabal.in), read from the
# configure output, as hadrian writes the .cabal file only later.
gi="$(sed -n 's/^project-version-for-lib *= *//p' "$B/hadrian/cfg/system.config").0"
[ "$gi" != ".0" ] || fail "no project-version-for-lib in $B/hadrian/cfg/system.config"
hadrian "_build/stage1/inplace/package.conf.d/ghc-internal-$gi-inplace.conf"
targets=(stage1:exe:ghc-bin)
for l in $LIBS; do targets+=("stage1:lib:$l"); done
hadrian "${targets[@]}"
GHC="$B/_build/ghc-stage1"
[ -x "$GHC" ] || fail "no $GHC"
ln -sfn "$GHC" "$OUT/ghc"
mapfile -t objs < <(find "$B/_build/stage1/lib" "$B/_build/stage1/rts/build" \
	\( -name '*.a' -o -name '*.o' \) -type f ! -empty | LC_ALL=C sort)
[ ${#objs[@]} -gt 0 ] || fail "the build holds no object of the target"
bash "$ROOT/tools/nonos-native-check" objects "$ARCH" "${objs[@]}" > "$OUT/native"
bash "$HERE/sections.sh" "${objs[@]}" >> "$OUT/native"
echo "objects: ${#objs[@]} of the target, none traps by itself" >> "$OUT/native"
mkdir -p "$OUT/hello-build"
cp "$HERE/hello.hs" "$OUT/hello-build/hello.hs"
for way in plain threaded; do
	flags=(-fPIC -pie -O -optl-Wl,--gc-sections)
	[ "$way" = plain ] || flags+=(-threaded)
	prog="$OUT/hello"
	[ "$way" = plain ] || prog="$OUT/hello-threaded"
	(cd "$OUT/hello-build" && rm -f hello.o hello.hi &&
		"$GHC" "${flags[@]}" -o "$prog" hello.hs) > "$OUT/hello-$way.log" 2>&1 ||
		{ cat "$OUT/hello-$way.log" >&2; fail "hello did not link with the $way runtime"; }
	bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$prog" "$MUSL" >> "$OUT/native"
done
echo "nonos_haskell: $OUT/ghc, $OUT/hello and $OUT/hello-threaded for $ARCH; $(cat "$OUT/native" | tr '\n' ' ')"
