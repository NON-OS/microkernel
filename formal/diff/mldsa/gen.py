# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded inputs for the ML-DSA-65 decoder differential: gen.py hint|z COUNT SEED.
# Hint parts are well formed, then about half are mutated (one index byte, one
# count, a count lowered, two indices swapped, all random). z groups are half
# random bytes, half two values drawn from the norm boundary or at random.
import random
import sys

OMEGA, K = 55, 6
EDGE = [196, 197, 2 ** 20 - 197, 2 ** 20 - 196]


def hint(rng):
    tot = rng.randint(0, OMEGA)
    cuts = sorted(rng.randint(0, tot) for _ in range(K - 1)) + [tot]
    idx, prev = [], 0
    for c in cuts:
        idx += sorted(rng.sample(range(256), c - prev))
        prev = c
    idx += [0] * (OMEGA - len(idx))
    cnt = cuts[:]
    m = rng.random()
    if m < 0.15:
        idx[rng.randrange(OMEGA)] = rng.randrange(256)
    elif m < 0.3:
        cnt[rng.randrange(K)] = rng.randrange(256)
    elif m < 0.4:
        i = rng.randrange(K)
        cnt[i] = max(0, cnt[i] - 1)
    elif m < 0.5 and tot > 1:
        i = rng.randrange(tot - 1)
        idx[i], idx[i + 1] = idx[i + 1], idx[i]
    elif m < 0.55:
        idx = [rng.randrange(256) for _ in range(OMEGA)]
        cnt = [rng.randrange(256) for _ in range(K)]
    return idx + cnt


def zgroup(rng):
    if rng.random() < 0.5:
        return [rng.randrange(256) for _ in range(5)]
    u0 = rng.choice(EDGE + [rng.randrange(2 ** 20)])
    u1 = rng.choice(EDGE + [rng.randrange(2 ** 20)])
    x = u0 | (u1 << 20)
    return [(x >> (8 * i)) & 255 for i in range(5)]


def main():
    mode, count, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    rng = random.Random(seed)
    make = hint if mode == "hint" else zgroup
    for _ in range(count):
        print("".join("%02x" % b for b in make(rng)))


main()
