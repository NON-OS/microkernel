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
`--check` fails unless every row of the capture table of ECONOMICS.md is this
those of run, so the page never shows a number the simulation does not give.
"""
import pathlib
import random
import re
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


def rows():
    rng = random.Random(SEED)
    return {(f"{q:.2f}", str(k)): run(q, k, rng) for q in SHARES for k in SPLITS}


def check(computed) -> int:
    """The table of ECONOMICS.md, each row equal to those of the simulation."""
    page = (pathlib.Path(__file__).resolve().parent.parent / "spec" / "ECONOMICS.md").read_text()
    quoted = re.findall(r"^\| (0\.\d\d) \| (\d+) \| (0\.\d{4}) \| (0\.\d{4}) \|$", page, re.M)
    bad = 0
    for q, k, p1, p2 in quoted:
        got = computed.get((q, k))
        if got is None or (f"{got[0]:.4f}", f"{got[1]:.4f}") != (p1, p2):
            print(f"capture sim: ECONOMICS row q={q} k={k} says {p1} {p2}, the run gives {got}",
                  file=sys.stderr)
            bad += 1
    if not quoted:
        print("capture sim: ECONOMICS.md has no capture table", file=sys.stderr)
        return 1
    if bad:
        return 1
    print(f"capture sim: ECONOMICS.md's {len(quoted)} rows are the simulation's")
    return 0


def main() -> int:
    computed = rows()
    if sys.argv[1:] == ["--check"]:
        return check(computed)
    print(f"honest machines {HONEST_MACHINES} x {HONEST_BOND_EACH} minBond; "
          f"{TRIALS} trials per row; seed {SEED}")
    print("| q | k machines | P(first panel) | P(first and appeal) |")
    print("|---|---:|---:|---:|")
    for (q, k), (p1, p2) in computed.items():
        print(f"| {q} | {k} | {p1:.4f} | {p2:.4f} |")
    return 0


if __name__ == "__main__":
    sys.exit(main())
