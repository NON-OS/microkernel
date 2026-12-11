#!/usr/bin/env bash
# Keep the four upstream assertions and link their native file fixture.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
src="${1:?name the pinned libc++ source directory}"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
prefix=std/input.output/iostream.format/print.fun
pattern='^std/input[.]output/iostream[.]format/print[.]fun/(print|println|vprint_nonunicode|vprint_unicode)[.]file$'
ONLY="$pattern" bash "$here/build-libcxx-test.sh" "$src" "$out"
if [ -s "$out/build-failures.txt" ] || [ -s "$out/skips.txt" ]; then
	echo 'check-print-fixture: a print file case did not link' >&2
	exit 1
fi
printf '%s\n' "$prefix"/{print,println,vprint_nonunicode,vprint_unicode}.file > "$out/expected"
cut -f 1 "$out/built.txt" | LC_ALL=C sort > "$out/linked"
cmp "$out/expected" "$out/linked"
while IFS=$'\t' read -r name id flags; do
	"${NM:-nm}" --undefined-only "$out/obj/$id.o" > "$out/symbols"
	if grep -Eq '[[:space:]]system$' "$out/symbols"; then
		printf 'check-print-fixture: %s invokes a shell\n' "$name" >&2
		exit 1
	fi
	for call in mkdtemp open close unlink rmdir; do
		grep -Eq "[[:space:]]$call\$" "$out/symbols"
	done
done < "$out/built.txt"
