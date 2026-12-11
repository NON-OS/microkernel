#!/usr/bin/env bash
# Check the pinned suite build report against its current-run inventories.
set -euo pipefail

src="${1:?name the pinned libc-test source directory}"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

printf 'functional/previous-run build-failed\n' > "$out/build-failures.txt"
bash "$here/build-libc-test.sh" "$src" "$out" > "$out/build.log"
if grep -Fq 'functional/previous-run ' "$out/build-failures.txt"; then
	echo "libc-test carried a failure from the previous build" >&2
	exit 1
fi

linked="$(awk 'END { print NR }' "$out/tests.txt")"
skipped="$(awk 'END { print NR }' "$out/skips.txt")"
failed="$(awk 'END { print NR }' "$out/build-failures.txt")"
expected="libc-test: $linked tests linked, $skipped skipped, $failed failed to build"
actual="$(awk '/^libc-test:/ { $1 = $1; print }' "$out/build.log")"
if [ "$actual" != "$expected" ]; then
	printf 'libc-test inventory mismatch\nexpected %s\nactual %s\n' "$expected" "$actual" >&2
	exit 1
fi
printf '%s\n' "$actual"
