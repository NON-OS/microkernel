# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""Two machines walked as one: a steps file whose lines before the first
`a:` or `b:` line are the prelude each machine walks, side by side, and
whose lines after it are taken in their order, each on the machine it
names. Two steps of its own carry what one machine says to the other:

    grab:NAME:REGEX[:SECS]  wait (default 600 s) for a line of this
                            machine's serial log, printed since its step
                            before this one began, that REGEX matches, and
                            keep its first group as NAME
    {NAME}                  in any step after it, on either machine, the
                            text grabbed; a name not grabbed fails the walk

A machine shows a link it made, the other types it: an invitation made on
one SimpleX window and taken on the other (tools/nonos-drive-pair). The
value grabbed is never printed, only its length.

    restart                 once the machine has powered off, start it
                            again on the disk it keeps; its log begins
                            again, and the next grab reads from there

A machine that keeps no disk has none to start again from: restart on it
fails the walk, as does a machine that has not powered off.

A walk whose steps name one machine alone boots that one: a person on
their own machine, with the rig the only other party."""

import re
import threading

from .step import size

SIDE = re.compile(r"\A([ab]):(.+)\Z")
NAME = re.compile(r"\{([A-Z][A-Z0-9_]*)\}")
GRAB_NAME = re.compile(r"[A-Z][A-Z0-9_]*\Z")
GRAB_WAIT_S = 600


class PairError(ValueError):
    pass


def parse(steps):
    """(prelude, body) of a pair walk's steps: the prelude both machines
    walk, then (machine, step) in order. PairError for a walk with no body,
    a prelude line after the body began, or a grab:NAME that is no name."""
    prelude, body = [], []
    for n, s in enumerate(steps, 1):
        m = SIDE.match(s)
        if not m:
            if body:
                raise PairError(f"step {n}: {s!r} names no machine, after the walk named one")
            prelude.append(s)
            continue
        side, step = m.groups()
        if step.startswith("grab:"):
            grab_parts(step, n)
        body.append((side, step))
    if not body:
        raise PairError("no step names a machine: a pair walk needs a: and b: steps")
    return tuple(prelude), tuple(body)


def sides(steps):
    """The machines the body of a pair walk names, in order: ("a", "b"), or
    the one side a walk of a machine alone names. PairError as parse."""
    return tuple(sorted({side for side, _ in parse(steps)[1]}))


def grab_parts(step, n=0):
    """(NAME, pattern, secs) of a grab: step, or PairError."""
    _, _, arg = step.partition(":")
    name, _, rest = arg.partition(":")
    timed = re.search(r":(\d+)\Z", rest)
    pattern, secs = (rest[:timed.start()], float(timed.group(1))) if timed else (rest, GRAB_WAIT_S)
    if not GRAB_NAME.match(name) or not pattern:
        raise PairError(f"step {n}: {step!r}: a grab takes NAME:REGEX[:SECS], NAME in capitals")
    try:
        if re.compile(pattern).groups < 1:
            raise PairError(f"step {n}: {step!r}: its pattern keeps no group")
    except re.error as why:
        raise PairError(f"step {n}: {step!r}: {why}") from None
    return name, re.compile(pattern), secs


def filled(step, kept):
    """`step` with each {NAME} the text kept for it; PairError for a name
    nothing grabbed."""
    missing = [n for n in NAME.findall(step) if n not in kept]
    if missing:
        raise PairError(f"{step!r}: nothing grabbed {missing[0]} before it")
    return NAME.sub(lambda m: kept[m.group(1)], step)


def grab(serial, since, pattern, secs, clock, sleep=0.5):
    """The first group of the first line of `serial` from byte `since` on
    that `pattern` matches, waiting up to `secs`; None when none came. A
    line counts once its end is written: a value still being printed would
    be taken cut short."""
    end = clock.time() + secs
    while True:
        with open(serial, "rb") as f:
            f.seek(since)
            whole = f.read().rpartition(b"\n")[0]
            for line in whole.decode(errors="replace").splitlines():
                m = pattern.search(line)
                if m:
                    return m.group(1)
        if clock.time() >= end:
            return None
        clock.sleep(sleep)


def walk(machines, steps, out, take, clock, given=None, restart=None):
    """Walk `steps` on `machines` ({"a": (q, serial), "b": ...}) with `take`
    (step.run: q, step, out, serial): the prelude on both side by side, then
    the body in order, each {NAME} of `given` known from the start. A
    restart step calls `restart(side)`, which gives the machine started again
    as (q, serial), or a str that says why it could not be. (True, None), or
    (False, why) at the first step that did not happen."""
    prelude, body = parse(steps)
    failed = {}

    def walk_prelude(side):
        q, serial = machines[side]
        for n, s in enumerate(prelude, 1):
            try:
                s = filled(s, dict(given or {}))
            except PairError as why:
                failed[side] = f"{side}: prelude step {n}: {why}"
                return
            if not take(q, s, out[side], serial):
                failed[side] = f"{side}: prelude step {n} {s!r} did not happen"
                return

    threads = [threading.Thread(target=walk_prelude, args=(side,)) for side in sorted(machines)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    if failed:
        return False, "; ".join(failed[s] for s in sorted(failed))
    kept, began = dict(given or {}), {side: size(serial) for side, (_, serial) in machines.items()}
    for n, (side, s) in enumerate(body, 1):
        q, serial = machines[side]
        since, began[side] = began[side], size(serial)
        try:
            step = filled(s, kept)
        except PairError as why:
            return False, f"{side}: step {n}: {why}"
        if step == "restart":
            again = restart(side) if restart else "this walk starts no machine again"
            if isinstance(again, str):
                return False, f"{side}: step {n}: restart: {again}"
            machines[side] = again
            began[side] = 0
            print(f"  {side}: started again", flush=True)
            continue
        if step.startswith("grab:"):
            name, pattern, secs = grab_parts(step, n)
            got = grab(serial, since, pattern, secs, clock)
            print(f"  {side}: grab {name}: {'NOT SEEN' if got is None else f'{len(got)} characters'}", flush=True)
            if got is None:
                return False, f"{side}: step {n}: grab {name}: no line matched in {secs:.0f} s"
            kept[name] = got
            continue
        if not take(q, step, out[side], serial):
            return False, f"{side}: step {n} {s!r} did not happen"
    return True, None
