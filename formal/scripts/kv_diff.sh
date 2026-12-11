#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of F-14: src/thought/kv built unchanged on the host
# against the Lean model of formal/Formal/Thought/Kv.lean on seeded call
# sequences, the whole state compared after every call. Fails on the first
# line that differs. Usage, from formal/ after lake build:
#   scripts/kv_diff.sh [WORKDIR] [COUNT] [SEED]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-10000}
seed=${3:-7}
mkdir -p "$work"
rustc --edition 2021 -O "$here/diff/kv/main.rs" -o "$work/kv"
python3 "$here/diff/kv/gen.py" "$count" "$seed" > "$work/kv.in"
# Directed: one page shared by 65,535 thoughts, then one more fork, which
# is refused as Shared with the state unchanged.
python3 -c 'print("q1;s a0 " + "f0 " * 65534 + "f0")' >> "$work/kv.in"
"$work/kv" < "$work/kv.in" > "$work/kv.rs.out"
(cd "$here" && lake env lean --run diff/kv/Run.lean "$work/kv.in") > "$work/kv.lean.out"
cmp "$work/kv.rs.out" "$work/kv.lean.out"
calls=$(tr ';' '\n' < "$work/kv.rs.out" | grep -c '|')
copies=$(grep -o ' cp[0-9]' "$work/kv.rs.out" | wc -l)
fulls=$(grep -o ' full ' "$work/kv.rs.out" | wc -l)
tail -1 "$work/kv.rs.out" | cut -c1-40 | grep -q '^ok ; shared 65535|' || { echo "kv_diff: directed MAX_SHARE case not refused"; exit 1; }
echo "kv_diff: directed MAX_SHARE fork refused as Shared, state unchanged, both sides"
echo "kv_diff: $count sequences, $calls calls, $copies copies, $fulls full, identical"
