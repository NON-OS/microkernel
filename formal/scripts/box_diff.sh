#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of F-16: the box rules of capsule_linux (boxed/preset,
# items, folders, dests) built unchanged on the host, with the real mask
# bits and a destination check that accepts every list (diff/box/policy.rs),
# against the Lean model of formal/Formal/Agent/Box.lean on seeded words
# and paths. Fails on the first line that differs. Usage, from formal/
# after lake build:
#   scripts/box_diff.sh [WORKDIR] [COUNT] [SEED]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-200000}
seed=${3:-7}
mkdir -p "$work"
rustc --edition 2021 -O --crate-type rlib --crate-name nonos_linux_policy \
  "$here/diff/box/policy.rs" -o "$work/libnonos_linux_policy.rlib"
rustc --edition 2021 -O "$here/diff/box/main.rs" \
  --extern nonos_linux_policy="$work/libnonos_linux_policy.rlib" -o "$work/box"
python3 "$here/diff/box/gen.py" "$count" "$seed" > "$work/box.in"
"$work/box" < "$work/box.in" > "$work/box.rs.out"
(cd "$here" && lake env lean --run diff/box/Run.lean "$work/box.in") > "$work/box.lean.out"
cmp "$work/box.rs.out" "$work/box.lean.out"
boxes=$(grep -vc ' refused$' "$work/box.rs.out" || true)
writes=$(grep -c ' 1$' "$work/box.rs.out" || true)
echo "box_diff: $count inputs, $boxes boxes parsed, $writes writes allowed, identical"
