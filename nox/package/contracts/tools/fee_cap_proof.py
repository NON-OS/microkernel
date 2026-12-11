#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""INVARIANTS.md I5, the cap itself, proven for every amount with z3.

FeeSplit.split(amount, feeBps) returns `amount * feeBps / 10000` in checked
uint256 arithmetic: the product reverts instead of wrapping, and EVM division
of non-negative values is floor division. So on every path that returns, the
fee is the integer floor((amount * feeBps) / 10000) with amount * feeBps <
2^256, and the integer division of z3 on non-negative integers is that floor. The
claim, for every such amount and every feeBps <= MAX_FEE_BPS (1000):

    fee * 10 <= amount

is proven by z3 finding no counterexample. Two controls keep it honest: the
same query with the cap at 1001 bps must find one (so the encoding can
fail), and the bit-vector form for 64-bit amounts is proven separately by
halmos over the compiled code (test/symbolic/FeeCapProof.t.sol), tying the
integer model to the bytes of the contract.

Usage: fee_cap_proof.py. Needs the z3 of python (pip install z3-solver).
"""
import sys

MAX_FEE_BPS, BPS = 1000, 10000


def counterexample(cap: int):
    import z3
    amount, bps = z3.Ints("amount feeBps")
    s = z3.Solver()
    s.set("timeout", 600_000)
    s.add(amount >= 0, bps >= 0, bps <= cap, amount * bps < 2**256)
    fee = (amount * bps) / BPS
    s.add(z3.Not(fee * 10 <= amount))
    r = s.check()
    if r == z3.unknown:
        sys.exit(f"fee cap proof: z3 gave up at cap {cap}: {s.reason_unknown()}")
    return s.model() if r == z3.sat else None


def main() -> int:
    held = counterexample(MAX_FEE_BPS)
    if held is not None:
        print(f"fee cap proof: counterexample {held}")
        return 1
    over = counterexample(MAX_FEE_BPS + 1)
    if over is None:
        print("fee cap proof: no counterexample even at 1001 bps; the encoding proves nothing")
        return 1
    print(f"fee cap proof: fee * 10 <= amount for every amount at <= {MAX_FEE_BPS} bps "
          f"(unsat); at {MAX_FEE_BPS + 1} bps z3 finds {over}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
