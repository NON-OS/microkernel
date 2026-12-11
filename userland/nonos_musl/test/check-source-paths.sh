#!/usr/bin/env bash
# Compare executables built from separate copies of the pinned suite.
set -euo pipefail

src="${1:?name the pinned libc-test source directory}"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

for trial in first second; do
	mkdir -p "$out/$trial/src"
	cp -R "$src/." "$out/$trial/src/"
	chmod -R u+w "$out/$trial/src"
	LC_ALL=C bash "$here/build-libc-test.sh" "$out/$trial/src" "$out/$trial/build"
done
cmp "$out/first/build/tests.txt" "$out/second/build/tests.txt"
cmp "$out/first/build/libc-test" "$out/second/build/libc-test"

strings -a "$out/first/build/libc-test" > "$out/diagnostics"
if grep -Fq "$out/" "$out/diagnostics"; then
	echo "libc-test diagnostics contain the build root" >&2
	exit 1
fi
grep -Fq 'libc-test/src/common/setrlim.c:' "$out/diagnostics"
grep -Fq 'libc-test/src/functional/crypt.c:' "$out/diagnostics"
