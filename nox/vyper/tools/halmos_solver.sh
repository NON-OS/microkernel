#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# A solver command for halmos, for the checks that multiply and divide
# 256-bit words: as bit-vectors the default solver times out on them, as
# integers they are decided at once.
#
# halmos first asks about a path with multiplication and division left as
# unknown functions, and asks again with both defined when the answer needs
# them. The first question goes to yices, the default of halmos; the second
# to the integer solver of z3 for bit-vectors. Both binaries come with
# halmos, at the versions it pins.
#
# Usage: halmos --solver-command tools/halmos_solver.sh ...
# halmos appends the path of the query.

set -uo pipefail
q=$1
if grep -q '^(define-fun f_evm_' "$q"; then
  # z3 4.12 prints a trace line "N: name := value" ahead of its answer in
  # this mode; it is no part of the SMT-LIB answer and is dropped.
  z3 tactic.default_tactic=smt sat.smt=true smt.bv.solver=2 "$q" 2>/dev/null \
    | grep -vE '^[0-9]+: .* := '
else
  yices-smt2 --smt2-model-format --bvconst-in-decimal "$q"
fi
