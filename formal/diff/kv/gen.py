# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded call sequences for the kv differential: gen.py COUNT SEED. A small
# pool (1 to 8 pages) so writes copy and the pool runs full; thoughts are
# spawned, forked, written (sometimes past their end), appended to and
# released; every thought index names a live thought.
import random
import sys


def case(rng):
    n = rng.randint(1, 8)
    ts = []
    ops = []
    for _ in range(rng.randint(1, 40)):
        m = rng.random()
        if not ts or m < 0.08:
            ops.append("s")
            ts.append(0)
        elif m < 0.3:
            j = rng.randrange(len(ts))
            ops.append(f"f{j}")
            ts.append(ts[j])
        elif m < 0.6:
            j = rng.randrange(len(ts))
            ops.append(f"w{j}.{rng.randrange(ts[j] + 2)}")
        elif m < 0.85:
            j = rng.randrange(len(ts))
            ops.append(f"a{j}")
            ts[j] += 1
        else:
            j = rng.randrange(len(ts))
            ops.append(f"r{j}")
            ts.pop(j)
    return f"{n};{' '.join(ops)}"


def main():
    count, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    for _ in range(count):
        print(case(rng))


main()
