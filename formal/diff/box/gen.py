# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Seeded box words and paths for the box differential: gen.py COUNT SEED.
# Folders and paths mix the run own folders with relative names, . and ..
# parts, empty parts (a double slash), a trailing slash, sibling prefixes
# (/tmpx, /tmp/outer), NUL bytes, spaces and Unicode look-alikes (a
# Cyrillic letter, a fullwidth or division slash). Destinations are always
# valid: the harness does not run the destination codec.
import random
import sys

OWN = [b"/tmp", b"/home", b"/root", b"/run", b"/var/tmp", b"/dev/shm"]
ODD = [b"", b"/", b"//tmp", b"/tmp/", b"/tmp//a", b"/tmp/./a", b"/tmp/../etc", b"tmp/a",
       b"/etc", b"/tmpx", b"/tm", b"/tmp\x00/a", b"/tmp/a b", "/tmр".encode(),
       "/tmp／a".encode(), "/tmp∕a".encode(), b"/TMP", b"/tmp/..", b"/home/.ssh"]
NAMES = [b"a", b"out", b"outer", b"b.c", b"..", b".", b"", b"x\x00"]
DESTS = [b"net:1.2.3.4:80", b"net:example.com:443", b"net:10.0.0.1:65535"]


def path(rng):
    if rng.random() < 0.3:
        return rng.choice(ODD)
    p = rng.choice(OWN)
    for _ in range(rng.randint(0, 3)):
        p += b"/" + rng.choice(NAMES)
    if rng.random() < 0.1:
        p += b"/"
    return p


def word(rng):
    m = rng.random()
    if m < 0.1:
        return rng.choice([b"strict", b"offline", b"learn"])
    if m < 0.15:
        return rng.choice([b"allow", b"STRICT", b"allow:", b"", b"strict "])
    its = [path(rng) for _ in range(rng.randint(1, 4))]
    its += rng.sample(DESTS, rng.randint(0, 2))
    rng.shuffle(its)
    return b"allow:" + b",".join(its)


def main():
    count, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    for _ in range(count):
        print(word(rng).hex() + "\t" + path(rng).hex())


main()
