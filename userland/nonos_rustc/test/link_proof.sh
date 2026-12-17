#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The link of rustc-test in its process (drive/link.rs, drive/lld.cpp) on
# the build machine, with ld.lld of LLVM 21 linked in as on NONOS:
#   link_proof.sh LLD_LIB LLD_INCLUDE LLVM_INCLUDE LLVM_LIB OUT
# LLD_LIB holds liblldELF.a and liblldCommon.a, LLVM_LIB libLLVM.so; lld
# of the build machine takes zlib, which the NONOS build leaves
# out (tools/nonos_rustc/bootstrap.py). A good link answers 0; an
# undefined symbol answers 1 with the error of lld; a cut object is a
# fatal error of lld, answered 1 with its message, and the process goes
# on to refuse the next link, as lld cannot run again after it.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
[ $# = 5 ] || { echo "usage: link_proof.sh LLD_LIB LLD_INCLUDE LLVM_INCLUDE LLVM_LIB OUT" >&2; exit 2; }
LLD_LIB="$1" LLD_INC="$2" LLVM_INC="$3" LLVM_LIB="$4"
mkdir -p "$5"
OUT="$(cd "$5" && pwd)"
clang++ -std=c++17 -O1 -fno-rtti -fPIC -c "$HERE/../drive/lld.cpp" -I"$LLD_INC" -I"$LLVM_INC" -o "$OUT/lld.o"
ar rcs "$OUT/librustc_test_lld.a" "$OUT/lld.o"
rustc --edition 2024 --crate-type rlib --crate-name rustc_codegen_ssa "$HERE/link_proof_hook.rs" -o "$OUT/librustc_codegen_ssa.rlib"
rustc --edition 2024 --extern rustc_codegen_ssa="$OUT/librustc_codegen_ssa.rlib" "$HERE/link_proof.rs" \
	-L "native=$OUT" -l static=rustc_test_lld -L "native=$LLD_LIB" -l static=lldELF -l static=lldCommon \
	-L "native=$LLVM_LIB" -l dylib=LLVM -l dylib=stdc++ -l dylib=z -C "link-arg=-Wl,-rpath,$LLVM_LIB" -o "$OUT/link_proof"
printf 'void _start(void) {}\n' | clang -x c -c -fPIC - -o "$OUT/start.o"
printf 'void absent(void);\nvoid _start(void) { absent(); }\n' | clang -x c -c -fPIC - -o "$OUT/undefined.o"
head -c 64 "$OUT/start.o" > "$OUT/corrupt.o"
"$OUT/link_proof" "$OUT" | tee "$OUT/link_proof.txt"
want=("start: Some(0) " "undefined: Some(1) ld.lld: error: undefined symbol: absent"
	"corrupt: Some(1) ld.lld: error: $OUT/corrupt.o: section header table goes past the end of the file"
	"start: refused ld.lld cannot run again in this process")
for w in "${want[@]}"; do grep -qF "$w" "$OUT/link_proof.txt" || { echo "link_proof: missing: $w" >&2; exit 1; }; done
[ -s "$OUT/start.out" ] || { echo "link_proof: no output written" >&2; exit 1; }
echo "link_proof: ok"
