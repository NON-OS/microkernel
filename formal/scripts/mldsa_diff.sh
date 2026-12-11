#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Differential check of the ML-DSA-65 decoders of F-11: the Lean definitions
# (MlDsaHint.rows, MlDsaVerify.zdec and chk) against the vendored PQClean C
# (unpack_sig, polyz_unpack, poly_chknorm) on seeded inputs. Fails on the
# first line that differs. Usage, from formal/ after lake build:
#   scripts/mldsa_diff.sh [WORKDIR] [HINT_COUNT] [Z_COUNT] [SEED]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$(mktemp -d)}
hints=${2:-200000}
zs=${3:-500000}
seed=${4:-7}
src="$here/../third_party/pqclean/crypto_sign/ml-dsa-65/clean"
common="$here/../third_party/pqclean/common"
mkdir -p "$work"
cc -O1 -I"$src" -I"$common" "$here/diff/mldsa/guards.c" "$src/packing.c" "$src/poly.c" \
  "$src/polyvec.c" "$src/ntt.c" "$src/reduce.c" "$src/rounding.c" "$src/symmetric-shake.c" \
  "$common/fips202.c" -o "$work/guards"
for mode in hint z; do
  count=$hints
  [ "$mode" = z ] && count=$zs
  python3 "$here/diff/mldsa/gen.py" "$mode" "$count" "$seed" > "$work/$mode.in"
  "$work/guards" "$mode" < "$work/$mode.in" > "$work/$mode.c.out"
  (cd "$here" && lake env lean --run diff/mldsa/Run.lean "$mode" "$work/$mode.in") > "$work/$mode.lean.out"
  cmp "$work/$mode.c.out" "$work/$mode.lean.out"
  echo "mldsa_diff $mode: $count inputs, $(grep -c '^0' "$work/$mode.c.out") refused, identical"
done
