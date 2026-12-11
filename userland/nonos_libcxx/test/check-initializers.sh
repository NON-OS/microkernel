#!/usr/bin/env bash
# Keep each case initializer out of process startup on both ELF targets.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
cases="$out/src/test/std/initializers"
mkdir -p "$cases"
cat > "$cases/first.pass.cpp" <<'CASE'
#include <iostream>
static volatile int ready;
__attribute__((constructor)) static void set_ready() { ready = 1; }
int main() { return ready != 1 || !std::cout.good(); }
CASE
printf 'int main() { return 0; }\n' > "$cases/second.pass.cpp"

unset ONLY
bash "$here/build-libcxx-test.sh" "$out/src" "$out/build"
test ! -s "$out/build/build-failures.txt"
test "$(awk 'END { print NR }' "$out/build/built.txt")" -eq 2
first="$(awk -F '\t' '$1 == "std/initializers/first" { print $2 }' "$out/build/built.txt")"
second="$(awk -F '\t' '$1 == "std/initializers/second" { print $2 }' "$out/build/built.txt")"
readelf="${READELF:-readelf}"
"$readelf" -SW "$out/build/obj/$first.o" > "$out/first-sections"
"$readelf" -SW "$out/build/obj/$second.o" > "$out/second-sections"
"$readelf" -dW "$out/build/libcxx-test" > "$out/dynamic"
"$readelf" -sW "$out/build/libcxx-test" > "$out/symbols"
grep -Eq "[[:space:]]${first}_init[[:space:]]+(INIT_ARRAY|PROGBITS)" "$out/first-sections"
if grep -Eq '[[:space:]]INIT_ARRAY[[:space:]]' "$out/second-sections"; then
	echo 'check-initializers: unexpected initializer in the second testcase' >&2
	exit 1
fi
# Retain the C++ standard streams initializer from libc++.a at startup.
grep -Eq '\(INIT_ARRAYSZ\)[[:space:]]+8 \(bytes\)' "$out/dynamic"
startup="$(awk '/\(INIT_ARRAY\)/ { print $NF }' "$out/dynamic")"
streams="$(awk '$NF == "_GLOBAL__I_000100" { print $2 }' "$out/symbols")"
test -n "$startup" && test -n "$streams" || exit 1
"$readelf" -rW "$out/build/libcxx-test" > "$out/relocations"
awk -v startup="${startup#0x}" -v streams="$streams" '
	function addr(value) { sub(/^0+/, "", value); return value }
	addr($1) == addr(startup) && addr($NF) == addr(streams) && $3 ~ /RELATIVE$/ { found = 1 }
	END { exit !found }' "$out/relocations"
grep -Eq "GLOBAL[[:space:]]+PROTECTED[[:space:]]+[0-9]+[[:space:]]+__start_${first}_init$" "$out/symbols"
grep -Eq "WEAK[[:space:]]+DEFAULT[[:space:]]+UND[[:space:]]+__start_${second}_init$" "$out/symbols"

for section in .init_array.101 .preinit_array .preinit_array.101 \
	.fini_array .fini_array.101 .ctors .ctors.65434 .dtors .dtors.65434; do
	cat > "$cases/unsupported.pass.cpp" <<CASE
static void initialize() {}
__attribute__((used, section("$section"))) static void (*entry)() = initialize;
int main() { return 0; }
CASE
	if bash "$here/build-libcxx-test.sh" "$out/src" "$out/build" > "$out/rejected" 2>&1; then
		printf 'check-initializers: accepted unsupported testcase section %s\n' "$section" >&2
		exit 1
	fi
	grep -Fq 'unsupported testcase initializer or finalizer in' "$out/rejected"
	grep -Fq " $section " "$out/rejected"
	test ! -e "$out/build/libcxx-test"
done
