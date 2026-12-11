#!/usr/bin/env bash
# Link representative upstream cases that require the experimental library.
set -euo pipefail

src="${1:?name the pinned libc++ source directory}"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

cat > "$out/expected" <<'CASES'
std/algorithms/alg.modifying.operations/alg.fill/pstl.fill
std/experimental/simd/simd.class/simd_alias
std/input.output/syncstream/osyncstream/assign
std/modules/std
std/numerics/numeric.ops/reduce/pstl.reduce
std/time/time.clock/time.clock.gps/time.clock.gps.members/from_utc
std/time/time.zone/time.zone.leap/cons.copy
CASES
pattern="$(sed 's/\./[.]/g' "$out/expected" | paste -sd '|' -)"
ONLY="^($pattern)$" bash "$here/build-libcxx-test.sh" "$src" "$out/build"
test ! -s "$out/build/build-failures.txt"
test ! -s "$out/build/skips.txt"
cut -f 1 "$out/build/built.txt" > "$out/actual"
cmp "$out/expected" "$out/actual"

mkdir -p "$out/incomplete-sysroot"
sed "s|@SYSROOT@|$out/incomplete-sysroot|g" "$here/../nonos-c++.in" > "$out/nonos-c++"
if bash "$out/nonos-c++" -std=c++23 -fexperimental-library \
	"$src/test/std/time/time.zone/time.zone.leap/cons.copy.pass.cpp" -o "$out/unexpected" 2>"$out/driver-error"; then
	echo "the driver accepted a missing experimental archive" >&2
	exit 1
fi
grep -Fq 'the experimental archive is missing from the sysroot' "$out/driver-error"
test ! -e "$out/unexpected"
