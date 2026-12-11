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
# The wasm build gives the native scalar tokens: tide-run on the scalar
# class and the wasm module under node, the same ids and count, the same
# 'out' line, or the exit status is 1.
#
#     userland/tide_wasm/check.sh MODEL.gguf [IDS [N]]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
model=$1 ids=${2:-1,2,3,4} n=${3:-32}
(cd "$here" && RUSTFLAGS="-C target-feature=+simd128" \
    cargo build -q --release --target wasm32-unknown-unknown)
(cd "$here/../tide_bench" && cargo build -q --release --bin tide-run)
wasm=$here/target/wasm32-unknown-unknown/release/tide_wasm.wasm
native=$("$here/../tide_bench/target/release/tide-run" "$model" "$ids" "$n" 1 scalar | grep '^out')
web=$(node "$here/run.mjs" "$wasm" "$model" "$ids" "$n" | grep '^out')
echo "native $native"
echo "wasm   $web"
[ "$native" = "$web" ] && echo "tide-wasm: the same tokens" || { echo "tide-wasm: tokens differ"; exit 1; }
