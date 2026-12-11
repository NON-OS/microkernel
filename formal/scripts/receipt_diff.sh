#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of F-17: userland/nonos_receipt frame.rs and chain.rs
# (with read.rs, link.rs, consts.rs, error.rs) built unchanged on the host,
# with a stand-in hash in place of BLAKE3 (diff/receipt/blake3.rs, the same
# function in Run.lean), against the Lean model of
# formal/Formal/Receipt/Chain.lean on seeded receipts. Fails on the first
# line that differs. Usage, from formal/ after lake build:
#   scripts/receipt_diff.sh [WORKDIR] [COUNT] [SEED]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-100000}
seed=${3:-7}
mkdir -p "$work"
d="$here/diff/receipt"
rustc --edition 2021 -O --crate-type rlib --crate-name blake3 "$d/blake3.rs" -o "$work/libblake3.rlib"
rustc --edition 2021 -O --crate-type rlib --crate-name receipt "$d/receipt.rs" \
  --extern blake3="$work/libblake3.rlib" -L "$work" -o "$work/libreceipt.rlib"
rustc --edition 2021 -O "$d/main.rs" --extern receipt="$work/libreceipt.rlib" -L "$work" -o "$work/receipt"
python3 "$d/gen.py" "$count" "$seed" > "$work/receipt.in"
"$work/receipt" < "$work/receipt.in" > "$work/receipt.rs.out"
(cd "$here" && lake env lean --run diff/receipt/Run.lean "$work/receipt.in") > "$work/receipt.lean.out"
cmp "$work/receipt.rs.out" "$work/receipt.lean.out"
framed=$(grep -vc '^refused$' "$work/receipt.rs.out" || true)
tails=$(grep -vE '^refused$| 0 [0-9a-f,]+$' "$work/receipt.rs.out" | wc -l)
echo "receipt_diff: $count inputs, $framed framed ($tails with a tail), identical"
