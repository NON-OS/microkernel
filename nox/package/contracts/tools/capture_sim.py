#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""How often an attacker holding share q of warmed bond, split over k
machines, wins a jury: three or more of five seats on the first panel,
and on the appeal panel drawn without the first five.

It draws as NoxJury._fill does: up to 64 tries, each a target uniform over
the warmed bond, skipping a machine already seated or excluded. Every
input below is a SIMULATION INPUT chosen to show the shape of the curve,
not a forecast of how many machines or how much bond there will be.
"""
import random
import sys

HONEST_MACHINES = 100          # SIMULATION INPUT
HONEST_BOND_EACH = 1.0         # SIMULATION INPUT, in units of minBond
SHARES = [0.10, 0.20, 0.33, 0.50]
SPLITS = [3, 6, 20]
TRIALS = 100_000
SEED = 1


def panel(weights, cum, total, rng, exclude):
    seats = []
    for _ in range(64):
        if len(seats) == 5:
            break
        target = rng.random() * total
        lo, hi = 0, len(cum) - 1
        while lo < hi:
            mid = (lo + hi) // 2
            if cum[mid] > target:
                hi = mid
            else:
                lo = mid + 1
        if lo in exclude or lo in seats:
            continue
        seats.append(lo)
    return seats


def run(q, k, rng):
    honest_total = HONEST_MACHINES * HONEST_BOND_EACH
    attacker_total = q / (1 - q) * honest_total
    weights = [HONEST_BOND_EACH] * HONEST_MACHINES + [attacker_total / k] * k
    cum, acc = [], 0.0
    for w in weights:
        acc += w
        cum.append(acc)
    attacker = set(range(HONEST_MACHINES, HONEST_MACHINES + k))
    first = both = 0
    for _ in range(TRIALS):
        s1 = panel(weights, cum, acc, rng, set())
        if sum(1 for s in s1 if s in attacker) < 3:
            continue
        first += 1
        s2 = panel(weights, cum, acc, rng, set(s1))
        if len(s2) == 5 and sum(1 for s in s2 if s in attacker) >= 3:
            both += 1
    return first / TRIALS, both / TRIALS


def main() -> int:
    rng = random.Random(SEED)
    print(f"honest machines {HONEST_MACHINES} x {HONEST_BOND_EACH} minBond; "
          f"{TRIALS} trials per row; seed {SEED}")
    print("| q | k machines | P(first panel) | P(first and appeal) |")
    print("|---|---:|---:|---:|")
    for q in SHARES:
        for k in SPLITS:
            p1, p2 = run(q, k, rng)
            print(f"| {q:.2f} | {k} | {p1:.4f} | {p2:.4f} |")
    return 0


if __name__ == "__main__":
    sys.exit(main())
