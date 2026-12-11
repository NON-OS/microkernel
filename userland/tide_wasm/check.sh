#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
#
# Both wasm builds give the native scalar tokens: tide-run on the scalar
# class, then the simd128 module and the threaded one (4 threads) under
# node, the same ids and count, the same 'out' line, or the exit status
# is 1.
#
#     userland/tide_wasm/check.sh MODEL.gguf [IDS [N]]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
model=$1 ids=${2:-1,2,3,4} n=${3:-32}
mt="-C target-feature=+simd128,+atomics,+bulk-memory,+mutable-globals"
for l in --shared-memory --max-memory=2147483648 --import-memory --export=__wasm_init_tls \
    --export=__tls_size --export=__tls_align --export=__stack_pointer; do mt="$mt -C link-arg=$l"; done
(cd "$here" && RUSTFLAGS="-C target-feature=+simd128" \
    cargo build -q --release --target wasm32-unknown-unknown)
(cd "$here" && RUSTFLAGS="$mt" cargo build -q --release --target wasm32-unknown-unknown \
    -Zbuild-std=std,panic_abort --target-dir target/mt)
(cd "$here/../tide_bench" && cargo build -q --release --bin tide-run)
native=$("$here/../tide_bench/target/release/tide-run" "$model" "$ids" "$n" 1 scalar | grep '^out')
echo "native   $native"
for wasm in target target/mt; do
    out=$(TIDE_THREADS=4 node "$here/run.mjs" "$here/$wasm/wasm32-unknown-unknown/release/tide_wasm.wasm" \
        "$model" "$ids" "$n" | grep '^out')
    echo "$wasm $out"
    [ "$native" = "$out" ] || { echo "tide-wasm: $wasm tokens differ"; exit 1; }
done
echo "tide-wasm: the same tokens"
