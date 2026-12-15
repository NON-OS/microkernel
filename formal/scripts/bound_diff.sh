#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of the review bound of the City: userland/city_agora
# bound.rs built unchanged on the host, and the Lean model of
# Formal/Agora/Bound.lean, run on the same seeded takes. Each prints 1 for
# a review taken and 0 for one refused; the outputs must be byte for byte
# the same. bound_diff.sh [WORKDIR] [COUNT] [SEED].
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-100000}
seed=${3:-7}
mkdir -p "$work"
d="$here/diff/bound"
rustc --edition 2021 -O --crate-type rlib --crate-name bound "$d/bound.rs" -o "$work/libbound.rlib"
rustc --edition 2021 -O "$d/main.rs" --extern bound="$work/libbound.rlib" -L "$work" -o "$work/bound"
python3 "$d/gen.py" "$count" "$seed" > "$work/bound.in"
"$work/bound" < "$work/bound.in" > "$work/bound.rs.out"
(cd "$here" && lake env lean --run diff/bound/Run.lean "$work/bound.in") > "$work/bound.lean.out"
cmp "$work/bound.rs.out" "$work/bound.lean.out"
taken=$(grep -c '^1' "$work/bound.rs.out" || true)
echo "bound_diff: $count takes, $taken taken, $((count - taken)) refused; identical"
