# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded packets for the door differential: gen.py COUNT SEED, one
# "FRESH HOPS BYTES..." a line, FRESH 1 for a new door, then 4 address
# bytes for IPv4 or 16 for IPv6. Addresses come from a few machines on and
# off the link, and from the edges of 169.254.0.0/16 and fe80::/10; most
# packets keep 255 hops, some lost one or more to a router.

import random
import sys


def addr(rng):
    if rng.random() < 0.5:
        head = rng.choice([[169, 254], [169, 253], [168, 254], [10, 0]])
        return head + [rng.randrange(3), rng.randrange(3)]
    first = rng.choice([0xFE, 0xFE, 0xFF, 0x20])
    second = rng.choice([0x80, 0xBF, 0xC0, 0x7F, 0x90])
    return [first, second] + [0] * 13 + [rng.randrange(3)]


def main():
    count, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    for _ in range(count):
        fresh = int(rng.random() < 0.05)
        hops = 255 if rng.random() < 0.8 else rng.choice([254, 64, 1, 0])
        print(fresh, hops, *addr(rng))


main()
