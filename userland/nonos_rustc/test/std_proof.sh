#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# What the recipe rests on, proved on the build machine without building
# rustc: one library tree of the pinned source, with the std of
# toolchain/nonos-std applied as build.sh applies it, serves both triples.
#   1. std, both panic runtimes, proc_macro and test checked for x86_64-nonos-user.
#   2. std of the musl triple rustc runs as, on the NONOS C library, linked
#      by nonos-c++ with C++ on libc++ (proof/, as rustc links LLVM), a
#      thread of std calling into it: nonos-native-check holds the program.
#   3. rustc refuses a proc-macro for x86_64-nonos-user (procmacro.py).
#
#   userland/nonos_rustc/test/std_proof.sh SRC NONOS_MUSL NONOS_LIBCXX OUT
# SRC is the unpacked Rust source (python3 -m nonos_rustc src). -Zbuild-std
# takes its library through __CARGO_TESTS_ONLY_SRC_ROOT, the one way cargo
# has to build std from a tree other than the rust-src of the toolchain.
set -euo pipefail
[ $# -eq 4 ] || { echo "usage: std_proof.sh SRC NONOS_MUSL NONOS_LIBCXX OUT" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
SRC="$(cd "$1" && pwd)" MUSL="$(cd "$2" && pwd)" LIBCXX="$(cd "$3" && pwd)"
mkdir -p "$4"
OUT="$(cd "$4" && pwd)"
date="$(cd "$ROOT/tools" && python3 -c 'from nonos_rustc import pins; print(pins.RUST_DATE)')"
export RUSTUP_TOOLCHAIN="nightly-$date" __CARGO_TESTS_ONLY_SRC_ROOT="$SRC/library"
mkdir -p "$OUT/sysroot/lib/rustlib/src"
ln -sfn "$SRC" "$OUT/sysroot/lib/rustlib/src/rust"
NONOS_RUST_SYSROOT="$OUT/sysroot" bash "$ROOT/toolchain/nonos-std/apply.sh" > /dev/null
crate() { # DIR MAIN
	mkdir -p "$1"
	printf '[package]\nname = "proof"\nversion = "0.0.0"\nedition = "2024"\n[[bin]]\nname = "proof"\npath = "%s"\n[workspace]\n' \
		"$2" > "$1/Cargo.toml"
}

crate "$OUT/nonos" "$HERE/hello.rs"
(cd "$OUT/nonos" && cargo check -q -j2 --target "$ROOT/userland/x86_64-nonos-user.json" \
	-Zbuild-std=std,panic_abort,panic_unwind,proc_macro,test -Zbuild-std-features=compiler-builtins-mem)
echo "std_proof: 1 std, both panic runtimes, proc_macro and test checked for x86_64-nonos-user"

crate "$OUT/host" "$HERE/proof/main.rs"
"$LIBCXX/nonos-c++" -c -O2 "$HERE/proof/cxx.cpp" -o "$OUT/host/cxx.o"
llvm-ar rcs "$OUT/host/libproofcxx.a" "$OUT/host/cxx.o"
(cd "$OUT/host" && RUSTFLAGS="-Clinker=$LIBCXX/nonos-c++ -Clink-self-contained=no -Ctarget-feature=+crt-static \
	-L$OUT/host -lstatic=proofcxx" cargo build -q -j2 --release --target x86_64-unknown-linux-musl \
	-Zbuild-std=std,panic_unwind)
bin="$OUT/host/target/x86_64-unknown-linux-musl/release/proof"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$bin" "$MUSL"
echo "std_proof: 2 $(stat -c %s "$bin") bytes, std of the musl triple on the NONOS C library"

printf 'extern crate proc_macro;\n#[proc_macro]\npub fn same(t: proc_macro::TokenStream) -> proc_macro::TokenStream { t }\n' \
	> "$OUT/macro.rs"
rlibs="$OUT/nonos/target/x86_64-nonos-user/debug/deps"
said="$(rustc --edition 2024 --crate-type proc-macro --target "$ROOT/userland/x86_64-nonos-user.json" \
	-L "$rlibs" "$OUT/macro.rs" -o "$OUT/macro" 2>&1 || true)"
grep -q 'dropping unsupported crate type `proc-macro`' <<< "$said" \
	|| { echo "std_proof: rustc did not refuse the proc-macro: $said" >&2; exit 1; }
echo "std_proof: 3 rustc refuses a proc-macro for x86_64-nonos-user"
