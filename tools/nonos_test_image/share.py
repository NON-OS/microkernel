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
boots again, shared boots first.

A row seldom waits its longest: most end within a minute of their first
line. With a record of what an earlier walk took (seen.py, seen.toml), a
row it timed is dealt by those seconds and a prelude by the longest one
it took, so the shares end near one another; a row it did not time is
dealt by its bound times the part of their bounds the timed rows took.
The most a share can wait stays the sum of the bounds."""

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


def units(rows, seen=None):
    """What is dealt: (row ids, the boot it joins or None, its own seconds
    at most, the seconds it is dealt by), in registry order. A row with a
    body that is not alone joins the boot of its prelude and machine; any
    other row is a boot of its own; the rows of the kept disk are one unit.
    A row `seen` timed is dealt by its seconds there; any other by its
    bound, times the part of their bounds the rows it timed took."""
    timed = (seen or {}).get("rows", {})
    kept = [r for r in rows if r.kept]
    parts = []
    for r in rows:
        if r.kept:
            if r is kept[0]:
                parts.append(([(k.id, bound(k.prelude)) for k in kept], None))
        elif r.body and not r.alone:
            parts.append(([(r.id, bound(BETWEEN) + bound(r.body))], (r.prelude, r.machine)))
        else:
            parts.append(([(r.id, bound(r.prelude))], None))
    known = [(timed[i], most) for each, _ in parts for i, most in each if i in timed]
    scale = sum(t for t, _ in known) / sum(m for _, m in known) if known and sum(m for _, m in known) else 1.0
    return [([i for i, _ in each], boot, sum(m for _, m in each),
             sum(timed[i] if i in timed else most * scale for i, most in each)) for each, boot in parts]


def shares(rows, n, seen=None):
    """The rows dealt over `n` shares: a list of n lists of row ids, each in
    registry order, and the seconds each share can wait at most. A unit goes,
    heaviest first by the seconds it is dealt by, to the share it leaves
    lightest, a boot it joins costing its prelude in a share that does not
    hold that boot yet; on a tie, to the first such share."""
    if n < 1:
        raise ShareError(f"{n} shares: at least one is needed")
    dealt_units = units(rows, seen)
    took = (seen or {}).get("prelude")
    prelude = {b: bound(b[0]) for b in {u[1] for u in dealt_units if u[1]}}
    paid = {b: min(most, took) if took is not None else most for b, most in prelude.items()}
    held, load, ids = [set() for _ in range(n)], [0.0] * n, [[] for _ in range(n)]
    weight = [0.0] * n
    for _, (rids, boot, most, by) in sorted(enumerate(dealt_units), key=lambda iu: (-iu[1][3], iu[0])):
        opens = [bool(boot) and boot not in held[j] for j in range(n)]
        cost = [by + (paid[boot] if opens[j] else 0.0) for j in range(n)]
        k = min((weight[j] + cost[j], j) for j in range(n))[1]
        weight[k] += cost[k]
        load[k] += most + (prelude[boot] if opens[k] else 0.0)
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


def share_of(rows, k, n, seen=None):
    """The rows of share k of n, in registry order, and the most seconds
    they can wait, each prelude counted once."""
    ids, load = shares(rows, n, seen)
    mine = set(ids[k - 1])
    return [r for r in rows if r.id in mine], load[k - 1]
