#!/usr/bin/env bash
# Compare the runner linked under two installed build locales.
set -euo pipefail

src="${1:?name the pinned libc-test source directory}"
alternate="${2:?name an installed locale with different path collation}"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

source_order() {
    LC_ALL="$1" bash -c 'cd "$1" && printf "%s\n" src/{functional,regression,math}/*.c' _ "$src"
}
source_order C > "$out/expected-order"
source_order "$alternate" > "$out/alternate-order"
if cmp -s "$out/expected-order" "$out/alternate-order"; then
    echo "the selected locales give these source names the same order" >&2
    exit 1
fi

LC_ALL=C bash "$here/build-libc-test.sh" "$src" "$out/c"
LC_ALL="$alternate" bash "$here/build-libc-test.sh" "$src" "$out/alternate"
cmp "$out/c/tests.txt" "$out/alternate/tests.txt"
cmp "$out/c/libc-test" "$out/alternate/libc-test"
