# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded takes for the bound differential: gen.py COUNT SEED, one "PEER NOW"
# a line, NOW in milliseconds. The clock mostly moves a few seconds, so a
# window fills past 256; at times it jumps a window or more, lands just
# before or on the end of a window, or goes back. Peers come from a crowd of
# addresses, or one peer sends many in a row.

import random
import sys

WINDOW = 3_600_000


def main():
    count, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    now, start, flood = 0, 0, 0
    for _ in range(count):
        m = rng.random()
        if m < 0.002:
            now += WINDOW + rng.randrange(3 * WINDOW)
        elif m < 0.004:
            now = max(0, now - rng.randrange(1, WINDOW))
        elif m < 0.006:
            now = start + WINDOW - rng.choice([1, 0])
        else:
            now += rng.randrange(20_000)
        if now - start >= WINDOW or now < start:
            start = now
        if flood == 0 and rng.random() < 0.01:
            flood = rng.randrange(20, 80)
        if flood:
            flood -= 1
            peer = 7
        else:
            peer = rng.randrange(1 << rng.choice([2, 6, 20, 63]))
        print(peer, now)


main()
