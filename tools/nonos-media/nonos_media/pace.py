# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Whether a scene goes at the pace of a person, read off its steps before
any take, so a scene that types, reads or moves faster than a person could
fails its test (test_pace.py):

- every line is typed key by key (`typed:`, `typed-slip:`), never by
  `type:`, which puts a key every 40 ms, a paste in all but name;
- no typed line goes faster than typist.TOP_WPM, measured on the schedule
  the take will send, from the same seed (capture.py);
- after a typed line the scene stops to read (`read:`) or waits on the
  screen (`idle:`) before the next key; a line written into a document
  (`wrote:`) shows no output and owes no reading;
- no key comes within OPEN_S of a step that opens a window (a click, or a
  chord in OPENERS): the window is let come up first;
- the pointer moves along a path (`glide:`), never jumps (`abs:`, `move:`);
- a label shown (`say:`) is short: at most LABEL_MAX characters, a name,
  not a claim.
"""

import hashlib

from . import typist

OPEN_S = 0.2
LABEL_MAX = 40
OPENERS = ("ctrl+alt+t", "meta_l+spc")
KEYS = ("key", "keyed", "typed", "typed-slip", "wrote", "hold", "type")
PAUSES = ("wait", "pause", "idle", "read", "until", "then")


def seed_of(steps):
    """The seed a take types with, as capture.take draws it."""
    return int(hashlib.sha256("\n".join(steps).encode()).hexdigest()[:12], 16)


def line_wpm(sched):
    """The pace of one typed line: its characters over the time its keys took,
    the pause before Enter left out."""
    keys = [g for g, chord, _ in sched if chord != ("ret",)]
    chars = sum(1 for _, chord, _ in sched if chord not in (("ret",), ("backspace",)))
    return 60 * chars / 5 / sum(keys) if keys and sum(keys) else 0.0


def paused(step):
    """Seconds a step surely holds the scene still; 0 for one that does not."""
    kind, _, arg = step.partition(":")
    if kind in ("wait", "pause"):
        return float(arg)
    if kind == "read":
        return typist.READ_BASE_S * 0.9
    if kind in ("idle", "until", "then"):
        return OPEN_S
    return 0.0


def problems(steps):
    """What in `steps` goes faster than a person, one line each; empty when
    none does."""
    out = []
    seed = seed_of(steps)
    owe_read = None
    opened = None
    for n, step in enumerate(steps, 1):
        kind, _, arg = step.partition(":")
        if kind == "type":
            out.append(f"{n}: type: pastes {arg!r}; type it with typed:")
        if kind in ("abs", "move"):
            out.append(f"{n}: {kind}: jumps the pointer; move it with glide:")
        if kind == "say" and len(arg) > LABEL_MAX:
            out.append(f"{n}: say: is {len(arg)} characters; a label is at most {LABEL_MAX}")
        if kind in KEYS:
            if owe_read is not None:
                out.append(f"{n}: a key before the line of {owe_read} was read; add read: or idle:")
            if opened is not None and opened[1] < OPEN_S:
                out.append(f"{n}: a key {opened[1]:.2f} s after the window opened at {opened[0]}")
            owe_read, opened = None, None
        if kind in PAUSES:
            owe_read = None if kind in ("read", "idle", "until", "then") else owe_read
            if opened is not None:
                opened = (opened[0], opened[1] + paused(step))
        if kind in ("typed", "typed-slip", "wrote"):
            wpm = line_wpm(typist.schedule(arg, seed, typo=kind == "typed-slip"))
            if wpm > typist.TOP_WPM:
                out.append(f"{n}: {arg!r} types at {wpm:.0f} words a minute, past {typist.TOP_WPM}")
            owe_read = n if kind != "wrote" else None
        if kind == "click" or (kind == "key" and arg in OPENERS):
            opened = (n, 0.0)
    return out
