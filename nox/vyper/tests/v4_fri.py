# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A Python mirror of the radix-8 FRI query checks of nox_verify v4 (NON-OS/STARKs
at a41bb8bb0dac, nonos-stark/src/fri_ext/verify.rs, fri/stop.rs), the
oracle the Vyper fold check is tested against. The fold group of each query is
folded three halvings per layer under beta, beta^2, beta^4 at the layer
coset points, and must equal its slot in the group of the next layer, or the
final polynomial at the final point of the query."""

from v4_wire import P

LOG_N, FOLD_LOG, SHIFT = 23, 3, 7
N = 1 << LOG_N
OMEGA = pow(7, (P - 1) >> LOG_N, P)
INV2 = (P + 1) // 2


def mul(a, b):
    return ((a[0] * b[0] + 7 * a[1] * b[1]) % P, (a[0] * b[1] + a[1] * b[0]) % P)


def fp2s(b, at, n):
    w = [int.from_bytes(b[at + 8 * k:at + 8 * k + 8], "little") for k in range(2 * n)]
    return [(w[2 * k], w[2 * k + 1]) for k in range(n)]


def fold(a, b, x, beta):
    even = ((a[0] + b[0]) * INV2 % P, (a[1] + b[1]) * INV2 % P)
    xi = pow(x, P - 2, P)
    odd = ((a[0] - b[0]) * INV2 * xi % P, (a[1] - b[1]) * INV2 * xi % P)
    t = mul(beta, odd)
    return ((even[0] + t[0]) % P, (even[1] + t[1]) % P)


def horner(coeffs, x):
    acc = (0, 0)
    for c in reversed(coeffs):
        acc = ((acc[0] * x + c[0]) % P, (acc[1] * x + c[1]) % P)
    return acc


def check(b, L, folds, positions):
    """True when the folds of every query hold; `L` is the layout of v4_wire.decode."""
    nl, fq = L["n_layers"], L["fri_queries"][0]
    fo, fn = L["final"]
    final = fp2s(b, fo + 4, fn)
    n_folds = nl * FOLD_LOG
    for k, q in enumerate(positions):
        groups = [fp2s(b, fq + (k * nl + m) * 128, 8) for m in range(nl)]
        for m in range(nl):
            h = m * FOLD_LOG
            stride = (N >> h) >> FOLD_LOG
            i = q % stride
            vals = list(groups[m])
            xs = [pow(SHIFT * pow(OMEGA, i + j * stride, P), 1 << h, P) for j in range(8)]
            beta, width = tuple(folds[m]), 8
            while width > 1:
                half = width // 2
                for j in range(half):
                    vals[j] = fold(vals[j], vals[j + half], xs[j], beta)
                    xs[j] = xs[j] * xs[j] % P
                width, beta = half, mul(beta, beta)
            if m + 1 < nl:
                want = groups[m + 1][(i // (stride >> FOLD_LOG)) % 8]
            else:
                x = pow(SHIFT * pow(OMEGA, q % (N >> n_folds), P), 1 << n_folds, P)
                want = horner(final, x)
            if vals[0] != want:
                return False
    return True
