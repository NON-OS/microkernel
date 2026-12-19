#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of the Mesh door: userland/tide_mesh link.rs built
# unchanged on the host, and the Lean model of Formal/Mesh/Door.lean, run
# on the same seeded packets. Each prints ok, offlink or other a packet;
# the outputs must be byte for byte the same. door_diff.sh [WORKDIR]
# [COUNT] [SEED].
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-100000}
seed=${3:-7}
mkdir -p "$work"
d="$here/diff/door"
rustc --edition 2021 -O --crate-type rlib --crate-name door "$d/door.rs" -o "$work/libdoor.rlib"
rustc --edition 2021 -O "$d/main.rs" --extern door="$work/libdoor.rlib" -L "$work" -o "$work/door"
python3 "$d/gen.py" "$count" "$seed" > "$work/door.in"
"$work/door" < "$work/door.in" > "$work/door.rs.out"
(cd "$here" && lake env lean --run diff/door/Run.lean "$work/door.in") > "$work/door.lean.out"
cmp "$work/door.rs.out" "$work/door.lean.out"
admitted=$(grep -c '^ok' "$work/door.rs.out" || true)
echo "door_diff: $count packets, $admitted admitted; identical"
