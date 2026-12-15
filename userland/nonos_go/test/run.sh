#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Go port, checked on the build machine without running a NONOS program,
# so for x86_64 and aarch64 alike:
#   userland/nonos_go/test/run.sh [nonos_go-out [arch]]
# arch is x86_64 (the default, GOARCH=amd64) or aarch64 (GOARCH=arm64); the
# toolchain in nonos_go-out (default target/nonos_go, from build.sh) builds
# for both. native/ and the proof program of userland/capsule_go_proof are
# each built for that machine into a static PIE with no loader and only
# relative relocations, whose every trap into the kernel (syscall, or svc on
# aarch64, read with llvm-objdump) is in one of the entries of the port that
# traps-<arch>.txt names; trap/, which traps in assembly of its own, is refused.
# Running the programs needs a booted image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) GOARCH=amd64 ;;
	aarch64) GOARCH=arm64 ;;
	*) echo "nonos_go test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_go}" && pwd)"
GO="$OUT/go/bin/go"
[ -x "$GO" ] || { echo "nonos_go test: no $GO: run userland/nonos_go/build.sh first" >&2; exit 1; }
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_go test: $*" >&2; exit 1; }
unset GOFLAGS GOROOT GOPATH
export GOOS=nonos GOARCH GOCACHE="$OUT/cache" GOTOOLCHAIN=local CGO_ENABLED=0

build() { (cd "$1" && "$GO" build -o "$WORK/$2" .) || fail "$1 does not build for nonos/$GOARCH"; }
build "$HERE/native" go_native
bash "$CHECK" program "$ARCH" "$WORK/go_native" --traps "$HERE/traps-$ARCH.txt" --pins "$WORK/go_native.pins" > "$WORK/go_native.log" ||
	fail "go_native is not native"
bash "$CHECK" pins "$ARCH" "$WORK/go_native" "$WORK/go_native.pins" > /dev/null || fail "the pin table of go_native is refused"
# The proof program by the script that builds the capsule, then held again.
bash "$ROOT/userland/capsule_go_proof/build.sh" "$GO" "$WORK/go_proof" "$ARCH" > /dev/null || fail "go_proof is not native"
bash "$CHECK" program "$ARCH" "$WORK/go_proof" --traps "$HERE/traps-$ARCH.txt" > "$WORK/go_proof.log"
bash "$CHECK" pins "$ARCH" "$WORK/go_proof" > /dev/null || fail "go_proof carries no pin table the check reads back"
# The list of the machine holds no entry the port does not have: go_proof
# holds each one, so no program can bring a function of its own under one of
# the names (the linker refuses a second definition). settls, the x86_64
# thread pointer, is in the x86_64 list alone.
llvm-objdump -d --no-show-raw-insn "$WORK/go_proof" > "$WORK/dis"
while read -r entry; do
	grep -q "<$entry>:$" "$WORK/dis" || fail "traps-$ARCH.txt names $entry, which go_proof does not hold"
done < "$HERE/traps-$ARCH.txt"

# A program that traps by itself is refused.
build "$HERE/trap" go_trap
if bash "$CHECK" program "$ARCH" "$WORK/go_trap" --traps "$HERE/traps-$ARCH.txt" > /dev/null 2> "$WORK/trap.log"; then
	fail "trap/ was taken as native"
fi
grep -q "traps into the kernel itself.* main.ownTrap" "$WORK/trap.log" ||
	{ cat "$WORK/trap.log" >&2; fail "trap/ refused for another reason"; }
detail() { sed 's/^[^:]*: [^:]*: //' "$WORK/$1.log"; }
echo "nonos_go test $ARCH: go_native: $(detail go_native); go_proof: $(detail go_proof); trap/ refused"
