# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded review records for the framing differential: gen.py COUNT SEED. A
# third are well formed (any stars, listing and text up to their limits, any
# signature bytes); the rest are one of: cut short anywhere, a byte past the
# end, another magic, version or reserved byte, a listing or text length past
# its limit or not the bytes that follow, or random bytes.

import random
import struct
import sys

HEAD, LISTING_MAX, TEXT_MAX, SIG = 116, 128, 1024, 64


def record(rng, magic=b"NRV1", version=1, reserved=(0, 0), ll=None, tl=None):
    listing = bytes(rng.randrange(256) for _ in range(rng.randint(0, LISTING_MAX)))
    text = bytes(rng.randrange(256) for _ in range(rng.choice([0, 3, 40, TEXT_MAX])))
    fields = bytes(rng.randrange(256) for _ in range(104))
    stars = rng.randrange(256)
    head = magic + bytes([version, stars, *reserved]) + fields
    head += struct.pack("<HH", len(listing) if ll is None else ll, len(text) if tl is None else tl)
    return head + listing + text + bytes(rng.randrange(256) for _ in range(SIG))


def mutate(rng):
    m = rng.randrange(10)
    if m == 0:
        whole = record(rng)
        return whole[: rng.randrange(len(whole))]
    if m == 1:
        return record(rng) + bytes([rng.randrange(256)])
    if m == 2:
        return record(rng, magic=rng.choice([b"NRV2", b"NRV0", b"nrv1"]))
    if m == 3:
        return record(rng, version=rng.choice([0, 2, 255]))
    if m == 4:
        return record(rng, reserved=rng.choice([(1, 0), (0, 1), (255, 255)]))
    if m == 5:
        return record(rng, ll=LISTING_MAX + rng.randint(1, 65535 - LISTING_MAX))
    if m == 6:
        return record(rng, tl=TEXT_MAX + rng.randint(1, 65535 - TEXT_MAX))
    if m == 7:
        return record(rng, ll=rng.randint(0, LISTING_MAX))
    if m == 8:
        return record(rng, tl=rng.randint(0, TEXT_MAX))
    return bytes(rng.randrange(256) for _ in range(rng.randint(0, 1400)))


def main():
    count, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    for _ in range(count):
        print((record(rng) if rng.random() < 0.33 else mutate(rng)).hex())


main()
