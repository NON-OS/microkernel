# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded inputs for the grant differential: gen.py COUNT SEED. Labels come
# from a small range so the sets overlap, in random order with repeats;
# tools are 64-bit words; some labels sit at the ends of the u64 range.
import random
import sys

EDGE = [0, 1, 2 ** 64 - 2, 2 ** 64 - 1]


def labels(rng):
    pool = list(range(10)) + EDGE
    return [rng.choice(pool) for _ in range(rng.randint(0, 14))]


def main():
    count, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    for _ in range(count):
        p, a, s = labels(rng), labels(rng), labels(rng)
        t, u = rng.getrandbits(64), rng.getrandbits(64)
        n, m = rng.randint(0, 1), rng.randint(0, 1)
        j = lambda v: ",".join(map(str, v))
        print(f"{j(p)};{t};{n};{j(a)};{u};{m};{j(s)}")


main()
