# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The rows of one walk dealt over several machines that walk at once, a
share each, so that no share is much longer than the others.

A row weighs the longest its steps can wait: the seconds of each wait,
the bound of each step that waits for a line, a `rounds:` step's body as
many times as it may run (bound). A row that shares a boot weighs its body,
and its share pays the prelude once for each boot it holds; a row with a
boot of its own weighs its whole steps, and the rows of the kept disk go
to one share together, in their order, as one unit. The units are dealt
heaviest first, each to the share it leaves lightest (shares), so rows of
one boot stay together until a share would grow past the others. Each share
walks its rows with tools/nonos-drive-rows --share K/N, which plans their
boots again, shared boots first."""

from .rows import BETWEEN

# What a step waits when it names no seconds (tools/nonos_drive/step.py,
# take; batch.py, EXPECT_SECS for `expect:`).
DEFAULT = {"until": 600.0, "after": 600.0, "then": 600.0, "expect": 60.0, "logged": 0.0}
# How long a `within:` step waits for its first line (step.WITHIN_WAIT).
WITHIN_FIRST = 120.0


class ShareError(ValueError):
    pass


def secs(text):
    try:
        return float(text)
    except ValueError:
        return 0.0


def step_bound(s):
    """The longest one step can wait, in seconds; 0 for a step that sends
    input and waits for nothing."""
    kind, _, arg = s.partition(":")
    if kind in DEFAULT:
        last = arg.rsplit(":", 1)
        timed = ":" in arg and last[-1].replace(".", "", 1).isdigit()
        return secs(last[-1]) if timed else DEFAULT[kind]
    if kind in ("upto", "ends", "none", "desktop", "wait", "pause"):
        return secs(arg.rsplit(":", 1)[-1])
    if kind in ("seek", "goto"):
        return secs(arg.split(":", 2)[-1])
    if kind == "within":
        return WITHIN_FIRST + secs(arg.rsplit(":", 1)[-1])
    if kind == "hold":
        return secs(arg.rsplit(":", 1)[-1]) / 1000
    if kind == "rounds":
        _, most, body = (arg.split(":", 2) + ["", ""])[:3]
        return secs(most) * bound(body.split(";"))
    return 0.0


def bound(steps):
    """The longest a list of steps can wait, in seconds."""
    return sum(step_bound(s) for s in steps)


def units(rows):
    """What is dealt: (row ids, the boot it joins or None, its own seconds),
    in registry order. A row with a body that is not alone joins the boot
    of its prelude and machine; any other row is a boot of its own; the rows
    of the kept disk are one unit."""
    out, kept = [], [r for r in rows if r.kept]
    for r in rows:
        if r.kept:
            if r is kept[0]:
                out.append(([k.id for k in kept], None, sum(bound(k.prelude) for k in kept)))
        elif r.body and not r.alone:
            out.append(([r.id], (r.prelude, r.machine), bound(BETWEEN) + bound(r.body)))
        else:
            out.append(([r.id], None, bound(r.prelude)))
    return out


def shares(rows, n):
    """The rows dealt over `n` shares: a list of n lists of row ids, each in
    registry order, and the seconds each share can wait at most. A unit goes,
    heaviest first, to the share it leaves lightest, a boot it joins costing
    its prelude in a share that does not hold that boot yet; on a tie, to the
    first such share."""
    if n < 1:
        raise ShareError(f"{n} shares: at least one is needed")
    prelude = {b: bound(b[0]) for b in {u[1] for u in units(rows) if u[1]}}
    held, load, ids = [set() for _ in range(n)], [0.0] * n, [[] for _ in range(n)]
    dealt = sorted(enumerate(units(rows)), key=lambda iu: (-iu[1][2], iu[0]))
    for _, (rids, boot, own) in dealt:
        def cost(k):
            return own + (prelude[boot] if boot and boot not in held[k] else 0.0)
        k = min(range(n), key=lambda k: (load[k] + cost(k), k))
        load[k] += cost(k)
        if boot:
            held[k].add(boot)
        ids[k].extend(rids)
    order = {r.id: i for i, r in enumerate(rows)}
    return [sorted(s, key=order.get) for s in ids], load


def parse(text):
    """(k, n) of a share written K/N, 1 <= K <= N."""
    k, slash, n = text.partition("/")
    if not slash or not k.isdigit() or not n.isdigit() or not 1 <= int(k) <= int(n):
        raise ShareError(f"{text!r} is not a share K/N with 1 <= K <= N")
    return int(k), int(n)


def share_of(rows, k, n):
    """The rows of share k of n, in registry order, and the most seconds
    they can wait, each prelude counted once."""
    ids, load = shares(rows, n)
    mine = set(ids[k - 1])
    return [r for r in rows if r.id in mine], load[k - 1]
