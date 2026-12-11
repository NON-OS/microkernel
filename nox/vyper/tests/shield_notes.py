# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The hashes of the note scheme, as a wallet computes them: NON-OS/STARKs'
layouts (ref/shield.py; air8/src/shield/hash.rs), held to its vectors in
vectors/shield. Each is a tagged Poseidon2 sponge: lane 6 the tag, lane 7 the
input length, lanes 0..3 overwritten by each chunk of four and a permutation
after each, the output lanes 0..3. The asset enters a commitment as five
32-bit limbs, low first, zero for ETH."""

import shield_poseidon as pos

CM, NF, NF_DUMMY, NK, PK = 1, 2, 3, 4, 5


def sponge(tag, x):
    """Lane 6 the tag, lane 7 the input length; chunks of four into lanes 0..3."""
    s = [0] * 6 + [tag, len(x)]
    for i in range(0, len(x), 4):
        chunk = list(x[i : i + 4]) + [0] * (4 - len(x[i : i + 4]))
        s = pos.permute(chunk + s[4:])
    return s[:4]


def keys(sk):
    nk = sponge(NK, sk)
    return nk, sponge(PK, nk)


def limbs(asset):
    """A 20-byte asset as five 32-bit limbs, low first; ETH is zeros."""
    x = int.from_bytes(asset, "big")
    return [(x >> (32 * i)) & 0xFFFFFFFF for i in range(5)]


def commit(pk, v, asset, rho):
    return pos.to_word(sponge(CM, list(pk) + [v] + limbs(asset) + list(rho)))


def nullifier(nk, cm, position):
    return pos.to_word(sponge(NF, list(nk) + pos.from_word(cm) + [position]))


def dummy_nullifier(seed):
    return pos.to_word(sponge(NF_DUMMY, list(seed) + [0] * 5))
