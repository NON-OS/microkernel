#!/usr/bin/env bash
# Compare linked assertion-bearing and module cases from separate source roots.
set -euo pipefail

src="${1:?name the pinned libc++ source directory}"
modules="${2:?name the installed libc++ module directory}"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
comparison=std/input.output/filesystems/class.path/path.member/path.compare
cases=("$comparison" std/modules/std std/modules/std.compat)

for trial in first second; do
	tree="$out/$trial"
	mkdir -p "$tree/src/test/support" "$tree/modules"
	cp -R "$src/test/support/." "$tree/src/test/support/"
	cp -R "$modules/." "$tree/modules/"
	for name in "${cases[@]}"; do
		mkdir -p "$tree/src/test/$(dirname "$name")"
		cp "$src/test/$name.pass.cpp" "$tree/src/test/$name.pass.cpp"
	done
	chmod -R u+w "$tree"
	ONLY='^(std/input.output/filesystems/class[.]path/path[.]member/path[.]compare|std/modules/std([.]compat)?)$' \
		TEST_MODULES="$tree/modules" bash "$here/build-libcxx-test.sh" "$tree/src" "$tree/build"
	test ! -s "$tree/build/build-failures.txt"
	test "$(awk 'END { print NR }' "$tree/build/built.txt")" -eq "${#cases[@]}"
done
cmp "$out/first/build/built.txt" "$out/second/build/built.txt"
cmp "$out/first/build/libcxx-test" "$out/second/build/libcxx-test"

strings -a "$out/first/build/libcxx-test" > "$out/diagnostics"
if grep -Fq "$out/" "$out/diagnostics"; then
	echo "libc++ test diagnostics contain the build root" >&2
	exit 1
fi
grep -Fxq "libcxx/test/$comparison.pass.cpp" "$out/diagnostics"
grep -Fxq 'libcxx/test/support/test_comparisons.h' "$out/diagnostics"
