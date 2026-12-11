# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded receipts for the chain differential: gen.py COUNT SEED. A third are
# well formed (header, seven links of small random bodies, sometimes a
# tail); the rest are one of: cut short anywhere, two links swapped, a link
# repeated or dropped, a kind, reserved or length field changed, a length
# past MAX_BODY, the magic, version or count changed.
import random
import struct
import sys

MAX_BODY = 1 << 20


def header(magic=b"NONOSRCP", version=1, count=7, reserved=0):
    return magic + struct.pack("<HHI", version, count, reserved)


def link(kind, body, reserved=0, length=None):
    n = len(body) if length is None else length
    return struct.pack("<HHI", kind, reserved, n) + body


def receipt(rng):
    bodies = [bytes(rng.randrange(256) for _ in range(rng.randint(0, 6))) for _ in range(7)]
    links = [link(k + 1, bodies[k]) for k in range(7)]
    tail = bytes(rng.randrange(256) for _ in range(rng.choice([0, 0, 3])))
    return header(), links, tail, bodies


def mutate(rng):
    h, links, tail, bodies = receipt(rng)
    m = rng.randrange(11)
    if m == 0:
        whole = h + b"".join(links) + tail
        return whole[: rng.randrange(len(whole))]
    if m == 1:
        i, j = rng.sample(range(7), 2)
        links[i], links[j] = links[j], links[i]
    elif m == 2:
        i = rng.randrange(7)
        links.insert(i, links[i])
    elif m == 3:
        links.pop(rng.randrange(7))
    elif m == 4:
        i = rng.randrange(7)
        links[i] = link(rng.randrange(9), bodies[i])
    elif m == 5:
        i = rng.randrange(7)
        links[i] = link(i + 1, bodies[i], reserved=rng.randint(1, 65535))
    elif m == 6:
        i = rng.randrange(7)
        links[i] = link(i + 1, bodies[i], length=len(bodies[i]) + rng.choice([-1, 1, 2]) % 7)
    elif m == 7:
        i = rng.randrange(7)
        links[i] = link(i + 1, bodies[i], length=MAX_BODY + rng.randint(1, 9))
    elif m == 8:
        h = header(magic=b"NONOSRCQ")
    elif m == 9:
        h = header(version=rng.choice([0, 2]), count=rng.choice([6, 7, 8]))
    else:
        h = header(reserved=rng.randint(1, 9))
    return h + b"".join(links) + tail


def main():
    count, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    for _ in range(count):
        if rng.random() < 0.33:
            h, links, tail, _ = receipt(rng)
            print((h + b"".join(links) + tail).hex())
        else:
            print(mutate(rng).hex())


main()
