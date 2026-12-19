#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Build rustc, cargo and rust-lld of the pinned nightly (tools/nonos_rustc/
# pins.py) to run on NONOS, and rustc-test, which carries them and builds
# hello world and ripgrep with them (README.md). The Rust bootstrap runs on
# the build machine with the bootstrap.toml of tools/nonos_rustc/bootstrap.py:
# the host is the musl triple linked with the NONOS C library and libc++
# (static PIEs, LLVM inside, no shared object), the targets that triple and
# x86_64-nonos-user, whose std is toolchain/nonos-std, applied to the
# library of the source as toolchain/nonos-std/apply.sh applies it.
#
#   userland/nonos_rustc/build.sh [out-dir]     (default target/nonos_rustc)
#
# It needs userland/nonos_musl/build.sh and userland/nonos_libcxx/build.sh
# for x86_64 (NONOS_MUSL and NONOS_LIBCXX, or target/nonos_musl and
# target/nonos_libcxx), the pinned nightly (rust-toolchain.toml) for the
# start object and the crate checks, NONOS_SRC_CACHE for the fetched files
# (default target/src-cache) and JOBS (default 2). The full build needs
# about 30 GB of disk; NONOS_RUSTC_PROOF=1 stops after what proves the
# recipe (the checked source, the patches, bootstrap.toml checked against
# the source, the vendored crates, the proc-macro check, test/std_proof.sh).
# Output: $OUT/rust (the carried toolchain), $OUT/bin/rustc-test, rust-lld
# and $OUT/sizes.txt, each stripped program against the bound it meets.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
fail() { echo "nonos_rustc: $*" >&2; exit 1; }
mkdir -p "${1:-$ROOT/target/nonos_rustc}"
OUT="$(cd "${1:-$ROOT/target/nonos_rustc}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
LIBCXX="$(cd "${NONOS_LIBCXX:-$ROOT/target/nonos_libcxx}" && pwd)"
[ -x "$MUSL/nonos-cc" ] || fail "no $MUSL/nonos-cc: run userland/nonos_musl/build.sh first"
[ -x "$LIBCXX/nonos-c++" ] || fail "no $LIBCXX/nonos-c++: run userland/nonos_libcxx/build.sh first"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
JOBS="${JOBS:-2}"
CHECK="$ROOT/tools/nonos-native-check"
py() { (cd "$ROOT/tools" && python3 -m "$@"); }

# The source held to its sha256, std of NONOS applied to its library, the
# patches once per unpacked tree, which is unpacked again when they change.
SRC="$(py nonos_rustc src "$CACHE" "$OUT")"
PATCHED="$(cat "$HERE"/patches/*.patch | sha256sum | cut -c1-64)"
if [ -f "$SRC/.nonos-patched" ] && [ "$(cat "$SRC/.nonos-patched")" != "$PATCHED" ]; then
	rm -rf "$SRC"
	SRC="$(py nonos_rustc src "$CACHE" "$OUT")"
fi
if [ ! -f "$SRC/.nonos-patched" ]; then
	mkdir -p "$OUT/sysroot/lib/rustlib/src"
	ln -sfn "$SRC" "$OUT/sysroot/lib/rustlib/src/rust"
	NONOS_RUST_SYSROOT="$OUT/sysroot" bash "$ROOT/toolchain/nonos-std/apply.sh" > /dev/null
	for p in "$HERE"/patches/*.patch; do patch -d "$SRC" -p1 -f -F 0 < "$p" > /dev/null; done
	echo "$PATCHED" > "$SRC/.nonos-patched"
fi
SPECS="$(py nonos_rustc spec "$ROOT" "$OUT/specs")"
# Stage 0 is the pinned nightly, the commit of the source (NONOS_RUST_STAGE0
# names its sysroot elsewhere): the bootstrap fetches nothing.
STAGE0="${NONOS_RUST_STAGE0:-$(cd "$ROOT" && rustc --print sysroot)}"
py nonos_rustc bootstrap "$SRC" "$MUSL" "$LIBCXX" "$JOBS" "$STAGE0" > "$OUT/bootstrap.toml"

# ripgrep with its kept lock, its crates vendored and held to their pin, and
# no proc-macro in what the build of it takes for NONOS.
CRATE="$(py nonos_rustc crate "$CACHE" "$OUT/rg" "$ROOT")"
VENDORED="$CACHE/$(py nonos_rustc pin VENDOR_TARBALL)"
[ -d "$CRATE/vendor" ] || py nonos_rustc vendor "$CRATE" "$VENDORED" > /dev/null
py nonos_rustc procmacro "$CRATE" "$ROOT/userland/x86_64-nonos-user.json"

if [ -n "${NONOS_RUSTC_PROOF:-}" ]; then
	bash "$HERE/test/std_proof.sh" "$SRC" "$MUSL" "$LIBCXX" "$OUT/proof"
	echo "nonos_rustc: proof of the recipe: source, patches, bootstrap.toml, vendored crates, std"
	exit 0
fi

# The bootstrap: stage 2 rustc, cargo and rust-lld for the host, std for
# both targets, and the rlibs of the compiler rustc-test links (rustc-dev).
B="$OUT/build"
(cd "$SRC" && RUST_TARGET_PATH="$SPECS" nice -n 10 python3 x.py dist --config "$OUT/bootstrap.toml" \
	--build-dir "$B" rustc rust-std cargo rustc-dev) > "$OUT/x.log" 2>&1 || {
	# x.log stays in the sandbox: the steps reached, every error, the tail.
	grep -nE '^(Building|Assembling|Dist|Uplifting|Copying) |error(\[|:)|^ *--> ' "$OUT/x.log" | tail -80 || true
	tail -40 "$OUT/x.log"; fail "x.py dist"; }
bash "$HERE/carry.sh" "$B" "$MUSL" "$OUT/rust" "$OUT/rust.native" "$OUT/bin/rust-lld"

# rustc-test: the pack of the carried toolchain, the crate and the test
# files, then the program, by the stage 1 compiler of the build machine for
# the host triple against the stage 2 rlibs and the cargo of the bootstrap,
# linked as rustc is.
py nonos_rustc.pack "$OUT/rustc-test.pack" --toolchain "$OUT/rust" --crate "$CRATE" --test "$HERE/test" --for-nonos "$ROOT"
DEV="$OUT/dev"
py nonos_rustc merge "$DEV" "$B"/dist/rust-std-*-x86_64-unknown-linux-musl.tar.* "$B"/dist/rustc-dev-*-x86_64-unknown-linux-musl.tar.* > /dev/null
mkdir -p "$OUT/bin"
# ld.lld of the bootstrap as a library, so a link runs in rustc-test (drive/link.rs).
H="$B/x86_64-unknown-linux-musl"
"$LIBCXX/nonos-c++" -std=c++17 -O2 -fno-rtti -c "$HERE/drive/lld.cpp" -I"$SRC/src/llvm-project/lld/include" \
	-I"$H/llvm/include" -o "$OUT/lld.o"
llvm-ar rcs "$OUT/librustc_test_lld.a" "$OUT/lld.o"
LINK=(--cfg link_in_process -L "native=$OUT" -l static=rustc_test_lld -L "native=$H/lld/lib" -l static=lldELF
	-l static=lldCommon -L "native=$H/llvm/lib")
for a in "$H"/llvm/lib/libLLVM*.a; do a="${a##*/lib}"; LINK+=(-l "static=${a%.a}"); done
# cargo and the compiler of the bootstrap as libraries (drive/cargo_lib.rs): rustc-dev holds rmeta alone,
# so each crate main.rs names is its rlib, the rest found beside; proc macros are a level up.
TOOLS=("$B"/x86_64-unknown-linux-gnu/stage*-tools/x86_64-unknown-linux-musl/release/deps)
RLIBS=("$B"/x86_64-unknown-linux-gnu/stage*-rustc/x86_64-unknown-linux-musl/release/deps)
[ "${#TOOLS[@]}${#RLIBS[@]}" = 11 ] && [ -d "${TOOLS[0]}" ] && [ -d "${RLIBS[0]}" ] ||
	fail "not one deps directory of cargo and of rustc in $B"
for c in "${TOOLS[0]}:cargo" "${TOOLS[0]}:cargo_util" "${TOOLS[0]}:flate2" "${RLIBS[0]}:rustc_driver" "${RLIBS[0]}:rustc_codegen_ssa"; do
	r=("${c%:*}/lib${c##*:}"-*.rlib)
	[ "${#r[@]}" = 1 ] && [ -f "${r[0]}" ] || fail "not one lib${c##*:} in ${c%:*}"
	LINK+=(--extern "${c##*:}=${r[0]}")
done
LINK+=(-L "dependency=${TOOLS[0]}" -L "dependency=${TOOLS[0]%/*/release/deps}/release/deps"
	-L "dependency=${RLIBS[0]}" -L "dependency=${RLIBS[0]%/*/release/deps}/release/deps")
RUSTC_TEST_PACK="$OUT/rustc-test.pack" "$B/x86_64-unknown-linux-gnu/stage1/bin/rustc" --edition 2024 -O \
	--sysroot "$DEV" --target x86_64-unknown-linux-musl -Ctarget-feature=+crt-static -Clinker="$LIBCXX/nonos-c++" \
	-Clink-self-contained=no "${LINK[@]}" "$HERE/drive/main.rs" -o "$OUT/rustc-test.full"
bash "$CHECK" program x86_64 "$OUT/rustc-test.full" "$MUSL" > "$OUT/rustc-test.native" || fail "rustc-test is not native"
llvm-strip -o "$OUT/bin/rustc-test" "$OUT/rustc-test.full"
rc=0
py nonos_rustc size "$ROOT" --tool rustc-test="$OUT/bin/rustc-test" \
	rust-lld="$OUT/bin/rust-lld" > "$OUT/sizes.txt" || rc=$?
[ "$rc" = 0 ] || [ "$rc" = 3 ] || fail "sizes not measured"
cat "$OUT/sizes.txt" "$OUT/rust.native" "$OUT/rustc-test.native"
[ "$rc" = 0 ] || echo "nonos_rustc: over a bound sizes.txt names (adr/0006-clang-lld-image-bound-rustc.md)"
