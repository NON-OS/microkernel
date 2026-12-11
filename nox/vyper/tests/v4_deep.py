# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A Python mirror of the DEEP consistency check of nox_verify v4 (NON-OS/STARKs
at a41bb8bb0dac, air/verify_ext_rounds.rs after the FRI, replay_pre.rs
mask_pair_*, fri_ext/deep_leaf.rs), the oracle the Vyper DEEP check is
tested against. At each query p, with x = 7 omega^p, the DEEP combination
of the row, the composition value and the periodic row must equal the
value FRI layer zero opens at p."""

from v4_fri import N, OMEGA, mul
from v4_wire import P

WIDTH, WINDOW, MASK = 33, 2, (31, 32)
G = pow(OMEGA, 1 << 9, P)  # the generator of the trace domain, 2^14 points


def sub(a, b):
    return ((a[0] - b[0]) % P, (a[1] - b[1]) % P)


def add(a, b):
    return ((a[0] + b[0]) % P, (a[1] + b[1]) % P)


def inv(a):
    n = (a[0] * a[0] - 7 * a[1] * a[1]) % P
    ni = pow(n, P - 2, P)
    return (a[0] * ni % P, (-a[1]) * ni % P)


def masked(deep):
    """The coefficient of Column b is X times column a, X^2 = 7, per window row."""
    d = list(deep)
    for k in range(WINDOW):
        a = d[k * WIDTH + MASK[0]]
        d[k * WIDTH + MASK[1]] = (7 * a[1] % P, a[0])
    return d


def check(b, L, deep_lanes, z, comp_z, positions):
    deep = masked([(deep_lanes[2 * i], deep_lanes[2 * i + 1]) for i in range(len(deep_lanes) // 2)])
    rd = lambda at: int.from_bytes(b[at:at + 8], "little")
    o, n_ood = L["ood"]
    frame = [(rd(o + 4 + 16 * i), rd(o + 12 + 16 * i)) for i in range(n_ood)]
    if any(frame[k * WIDTH + MASK[1]] != (0, 0) for k in range(WINDOW)):
        return False
    po, n_per = L["periodic_z"]
    pz = [(rd(po + 4 + 16 * i), rd(po + 12 + 16 * i)) for i in range(n_per)]
    qa, w = L["queries"]
    nl = L["n_layers"]
    for k, p in enumerate(positions):
        row = qa + k * (8 * w + 16)
        trace = [rd(row + 8 * c) for c in range(w)]
        comp = (rd(row + 8 * w), rd(row + 8 * w + 8))
        prow = [rd(L["openings"] + 8 * (k * n_per + i)) for i in range(n_per)]
        slot = p // (N >> 3)
        at = L["fri_queries"][0] + k * nl * 128 + 16 * slot
        want = (rd(at), rd(at + 8))
        x = 7 * pow(OMEGA, p, P) % P
        acc = (0, 0)
        for r in range(WINDOW):
            zk = mul(z, (pow(G, r, P), 0))
            ixz = inv(sub((x, 0), zk))
            for c in range(WIDTH):
                t = mul(sub((trace[c], 0), frame[r * WIDTH + c]), ixz)
                acc = add(acc, mul(deep[r * WIDTH + c], t))
        ixz = inv(sub((x, 0), z))
        acc = add(acc, mul(deep[WIDTH * WINDOW], mul(sub(comp, comp_z), ixz)))
        for i in range(n_per):
            t = mul(sub((prow[i], 0), pz[i]), ixz)
            acc = add(acc, mul(deep[WIDTH * WINDOW + 1 + i], t))
        if acc != want:
            return False
    return True
