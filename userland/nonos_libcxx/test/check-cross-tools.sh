#!/usr/bin/env bash
# Prepare the case objects of another machine with LLVM even when NM and
# OBJCOPY name the binutils of the build machine, as the Nix build
# environment does: binutils on x86_64 cannot read an aarch64 object.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
mkdir -p "$out/src/test/std/cross"
printf 'int main() { return 0; }\n' > "$out/src/test/std/cross/one.pass.cpp"
printf '#!/bin/sh\nexec clang++ --target=aarch64-linux-gnu "$@"\n' > "$out/cxx"
printf '#!/bin/sh\nexec clang --target=aarch64-linux-gnu "$@"\n' > "$out/cc"
chmod +x "$out/cxx" "$out/cc"

unset ONLY
# The link needs an aarch64 C library, which this check has none of: it
# fails after the case objects are prepared and listed.
NM=nm OBJCOPY=objcopy TEST_CXX="$out/cxx" TEST_CC="$out/cc" \
	bash "$here/build-libcxx-test.sh" "$out/src" "$out/build" aarch64 > "$out/log" 2>&1 || true
if [ -s "$out/build/build-failures.txt" ] || [ "$(awk 'END { print NR }' "$out/build/built.txt")" -ne 1 ]; then
	echo "check-cross-tools: the aarch64 case was not prepared" >&2
	sed 's/^/    /' "$out/log" | tail -5 >&2
	exit 1
fi
echo "check-cross-tools: the aarch64 case prepared with LLVM"
