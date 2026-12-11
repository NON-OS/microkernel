#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of F-15: src/thought/grant built unchanged on the host
# (narrow, recall, Grants::new) against the Lean definitions of
# formal/Formal/Thought on seeded inputs. Fails on the first line that
# differs. Usage, from formal/ after lake build:
#   scripts/grant_diff.sh [WORKDIR] [COUNT] [SEED]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-200000}
seed=${3:-7}
mkdir -p "$work"
rustc --edition 2021 -O "$here/diff/grant/main.rs" -o "$work/grant"
python3 "$here/diff/grant/gen.py" "$count" "$seed" > "$work/grant.in"
"$work/grant" < "$work/grant.in" > "$work/grant.rs.out"
(cd "$here" && lake env lean --run diff/grant/Run.lean "$work/grant.in") > "$work/grant.lean.out"
cmp "$work/grant.rs.out" "$work/grant.lean.out"
echo "grant_diff: $count inputs, $(awk -F';' '$4 == ""' "$work/grant.rs.out" | wc -l) with nothing kept, identical"
