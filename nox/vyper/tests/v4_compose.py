# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A Python mirror of the composition of nox_verify v4 at z (NON-OS/STARKs at
a41bb8bb0dac, nox_verify/src/program.rs `parse` and `eval`,
nonos-stark/src/air/composition.rs `compose_ext`), the oracle the Vyper
composition is tested against. The transition outputs of the image are taken
over the frame, the periodic claims and the challenges, divided by the
vanishing polynomial with the exempt rows removed; each boundary is
divided by the point of its row; both are batched by the powers of alpha."""

from v4_deep import add, inv, sub
from v4_fri import mul
from v4_wire import P


def parse(img):
    at = [0]

    def take(n):
        s = img[at[0]:at[0] + n]
        at[0] += n
        return int.from_bytes(s, "big")

    n_ops, n_out, n_bnd, n_rows, n_frame, n_per = (take(2) for _ in range(6))
    log_t, n_exempt = take(1), take(1)
    exempt = [take(8) for _ in range(n_exempt)]
    ops = []
    for _ in range(n_ops):
        tag = take(1)
        if tag == 0:
            ops.append((0, take(8), take(8)))
        elif tag == 1:
            ops.append((1, take(2), 0))
        else:
            ops.append((tag, take(2), take(2)))
    outs = [take(2) for _ in range(n_out)]
    rows = [take(8) for _ in range(n_rows)]
    bnd = []
    for _ in range(n_bnd):
        col, row, src = take(1), take(2), take(1)
        bnd.append((col, rows[row], src, take(8) if src == 0 else take(1)))
    assert at[0] == len(img)
    return {"log_t": log_t, "n_frame": n_frame, "n_per": n_per, "exempt": exempt,
            "ops": ops, "outs": outs, "bnd": bnd}


def compose(prog, frame, periodic, beta, gamma, alpha, z, words):
    chal = [(beta[0], 0), (beta[1], 0), (gamma[0], 0), (gamma[1], 0)]
    inputs = frame + periodic + chal
    vals = []
    for tag, a, b in prog["ops"]:
        if tag == 0:
            vals.append((a, b))
        elif tag == 1:
            vals.append(inputs[a])
        elif tag == 2:
            vals.append(add(vals[a], vals[b]))
        elif tag == 3:
            vals.append(sub(vals[a], vals[b]))
        else:
            vals.append(mul(vals[a], vals[b]))
    zt = z
    for _ in range(prog["log_t"]):
        zt = mul(zt, zt)
    zh = inv(sub(zt, (1, 0)))
    ex = (1, 0)
    for e in prog["exempt"]:
        ex = mul(ex, sub(z, (e, 0)))
    scale = mul(ex, zh)
    acc, power = (0, 0), (1, 0)
    for o in prog["outs"]:
        acc = add(acc, mul(power, mul(vals[o], scale)))
        power = mul(power, alpha)
    for col, pt, src, v in prog["bnd"]:
        expected = v if src == 0 else words[v]
        t = mul(sub(frame[col], (expected, 0)), inv(sub(z, (pt, 0))))
        acc = add(acc, mul(power, t))
        power = mul(power, alpha)
    return acc
