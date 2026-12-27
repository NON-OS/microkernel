# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The files of the Qwen tier the seal lays on the release stick, as inputs:
where each must be before the seal starts, its size and its sha256, which
of them are not there yet, and the command that fetches them. The seal reads
them from there and fetches nothing once it has started (tools/nonos_seal/
media.py), so nonos-need seal and the seal's own list of inputs name each
one missing before any long step."""

import os

from .pins import check, pins
from .upstream import upstream

# The tier of the stick; tools/nonos_seal/media.py STICK_TIER, held equal by
# test_stick.py, and STICK_TIER in userland/capsule_model_fetch/src/need.rs.
TIER = "qwen3-0.6b"
FILES = "target/models/files"


def files(tier=TIER):
    """[(path under the checkout, bytes, sha256)] of each file of `tier`."""
    return [(f"{FILES}/{upstream(name)}", size, digest) for name, size, digest in pins()[tier]]


def wanting(root, tier=TIER, deep=True):
    """The files of `tier` not where the seal reads them: absent, of another
    size, or (`deep`) of another sha256."""
    out = []
    for rel, size, digest in files(tier):
        path = os.path.join(root, rel)
        there = check(path, size, digest) if deep else os.path.isfile(path) and os.path.getsize(path) == size
        if not there:
            out.append((rel, size, digest))
    return out


def fetch_command(tier=TIER):
    return f"python3 tools/nonos-qwen-tier.py fetch {tier} --dir {FILES}"


def line(rel, size, digest, tier=TIER):
    """The line of one file wanting, as nonos-need and the seal say it."""
    return (f"{rel}, {size} bytes, sha256 {digest}: the seal lays it on the stick and fetches nothing "
            f"once it starts; {fetch_command(tier)} fetches it")
