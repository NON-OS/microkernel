#!/usr/bin/env bash
# Check that the runner records failed builds in a stable order.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
cases="$out/src/test/std/containers"
mkdir -p "$cases"
printf 'int main() { return 0; }\n' > "$cases/survivor.pass.cpp"
printf '#error intentional compile failure\n' > "$cases/first.pass.cpp"
cp "$cases/first.pass.cpp" "$cases/second.pass.cpp"

export SOURCE_CXX="${TEST_CXX:-$root/target/nonos_libcxx/nonos-c++}"
{
	printf '#!%s\n' "$(command -v bash)"
	cat <<'WRAPPER'
set -eu
for arg in "$@"; do
	case "$arg" in
		*/"$DELAYED_CASE".pass.cpp)
			for attempt in {1..100}; do
				[ -s "$FAILURES_FILE" ] && break
				sleep 0.1
			done
			test -s "$FAILURES_FILE"
			break ;;
	esac
done
exec "$SOURCE_CXX" "$@"
WRAPPER
} > "$out/compiler"
chmod +x "$out/compiler"

for trial in first second; do
	DELAYED_CASE="$trial" FAILURES_FILE="$out/$trial/build-failures.txt" \
		TEST_CXX="$out/compiler" JOBS=3 bash "$here/build-libcxx-test.sh" "$out/src" "$out/$trial"
	test "$(awk 'END { print NR }' "$out/$trial/build-failures.txt")" -eq 2
	test "$(awk 'END { print NR }' "$out/$trial/built.txt")" -eq 1
done
cmp "$out/first/libcxx-test" "$out/second/libcxx-test"
cmp "$out/first/build-failures.txt" "$out/second/build-failures.txt"
