#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of the Mesh pairing machines: the pair_trace example
# of userland/tide_mesh runs shows.rs and types.rs unchanged against each
# other while messages are lost, replayed, cut, re-headed or changed, and
# writes what each machine heard; the Lean model of Formal/Mesh/Pair.lean
# runs on those messages. Each prints what every machine answered; the
# outputs must be byte for byte the same. pair_diff.sh [WORKDIR] [COUNT]
# [SEED].
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
count=${2:-3000}
seed=${3:-7}
mkdir -p "$work"
CARGO_TARGET_DIR="$work/target" cargo run -q --release --locked \
  --manifest-path "$here/../userland/tide_mesh/Cargo.toml" --example pair_trace -- \
  "$count" "$seed" "$work/pair.in" "$work/pair.rs.out"
(cd "$here" && lake env lean --run diff/pair/Run.lean "$work/pair.in") > "$work/pair.lean.out"
cmp "$work/pair.rs.out" "$work/pair.lean.out"
pairs=$(grep -c ' p$' "$work/pair.rs.out" || true)
echo "pair_diff: $count attempts, $(wc -l < "$work/pair.rs.out") messages, $pairs pairs made; identical"
