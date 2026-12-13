#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of the review framing: userland/nonos_review frame.rs
# (with consts.rs and refused.rs) built unchanged on the host, and the Lean
# model of Formal/Review/Frame.lean, run on the same seeded records. Each
# prints the four parts it cut or the refusal it made; the outputs must be
# byte for byte the same. review_diff.sh [WORKDIR] [COUNT] [SEED].
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-100000}
seed=${3:-7}
mkdir -p "$work"
d="$here/diff/review"
rustc --edition 2021 -O --crate-type rlib --crate-name review "$d/review.rs" -o "$work/libreview.rlib"
rustc --edition 2021 -O "$d/main.rs" --extern review="$work/libreview.rlib" -L "$work" -o "$work/review"
python3 "$d/gen.py" "$count" "$seed" > "$work/review.in"
"$work/review" < "$work/review.in" > "$work/review.rs.out"
(cd "$here" && lake env lean --run diff/review/Run.lean "$work/review.in") > "$work/review.lean.out"
cmp "$work/review.rs.out" "$work/review.lean.out"
framed=$(grep -vc '^refused' "$work/review.rs.out" || true)
kinds=$(grep -o '^refused [a-z]*' "$work/review.rs.out" | sort | uniq -c | awk '{printf "%s %s, ", $3, $1}')
echo "review_diff: $count inputs, $framed framed, refused: ${kinds%, }; identical"
