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
# Fetches what CMP-AGT runs another agent stack with, and refuses any byte
# that differs from its pin: the model the forge asks on the 4 GB class,
# pinned in the tree (userland/capsule_linux/src/linux/file/models), the
# llama.cpp commit tools/nix/sources.txt pins, whose llama-server serves it
# to both, and Goose, the stack compared, whose release has no published
# sum, so its pin is the sha256 of the file as fetched on 2026-12-21. It
# fetches once into the directory given and checks again on every call.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
mkdir -p "$dir"
cd "$dir"

model=qwen2.5-coder-1.5b-instruct-q4_k_m.gguf
model_sha=cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046
goose=goose-x86_64-unknown-linux-gnu.tar.bz2
goose_sha=60d18abe7a93a38b4986192e317e11346761c4d25a5bd6faf831a1fc3246f4ad
llama=00af63567a3ac073919be039db8492f229de5ffc

[ -f "$model" ] || curl -fsSL -o "$model" \
    "https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/main/$model"
echo "$model_sha  $model" | sha256sum -c -
[ -f "$goose" ] || curl -fsSL -o "$goose" "https://github.com/block/goose/releases/download/v1.64.0/$goose"
echo "$goose_sha  $goose" | sha256sum -c -

if [ ! -d llama.cpp ]; then
    git init -q llama.cpp
    git -C llama.cpp fetch -q --depth 1 https://github.com/ggml-org/llama.cpp "$llama"
    git -C llama.cpp checkout -q --detach FETCH_HEAD
fi
got=$(git -C llama.cpp rev-parse HEAD)
[ "$got" = "$llama" ] || { echo "fetch_pins: llama.cpp at $got, pinned $llama" >&2; exit 1; }

# Unpacked only after the archive passed its check above.
[ -x goose ] || tar xjf "$goose"
echo "fetch_pins: $model, $goose and llama.cpp $llama match their pins"
