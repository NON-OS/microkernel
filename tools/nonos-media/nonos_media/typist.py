# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Typing with human timing, into a VM, as key presses: nothing is pasted.

A line is turned into a schedule first (schedule()), from a seed, so the
same scene types the same way on every take and the timing can be tested:

- a speed drawn once per line between 60 and 90 words a minute (five
  characters a word), and between keys a lognormal interval around it
  (sigma SIGMA), each key held a short lognormal dwell;
- a longer interval after a space and before a shifted character;
- a pause before Enter, as a person reads the line over, and none after
  it (the scene waits on the output, `idle:`);
- at most one typo, only on a line typed with `human-typo:`: a neighbour
  key on the QWERTY layout, a beat, a backspace, the right key.

play() sends the schedule as QMP key events, each key down then up, with
the intervals slept between. The VM sees keyboard input and nothing else.

Steps a scene may take for it (capture.py):

    human:TEXT         type TEXT at human timing, then Enter
    human-typo:TEXT    the same, with the one typo
    human-keys:A+B     one chord, at human timing (a tmux prefix, Ctrl+C)
    idle:SECS[:MAX]    wait until the screen holds still for SECS (at most
                       MAX seconds), as a person reads output when it ends
"""

import hashlib
import math
import random
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "userland/capsule_install/e2e"))
from qmp import NAMES, SHIFTED, keys_for  # noqa: E402

WPM = (60, 90)
SIGMA = 0.35
DWELL_S = 0.085
SPACE_EXTRA = 1.25
SHIFT_EXTRA = 1.3
ENTER_PAUSE_S = (0.35, 0.9)
TYPO_BEAT_S = (0.18, 0.4)
ROWS = ["`1234567890-=", "qwertyuiop[]\\", "asdfghjkl;'", "zxcvbnm,./"]


def neighbour(ch, rng):
    """A key next to `ch` on a US QWERTY keyboard, the same case."""
    low = ch.lower()
    for r, row in enumerate(ROWS):
        c = row.find(low)
        if c < 0:
            continue
        near = [row[i] for i in (c - 1, c + 1) if 0 <= i < len(row)]
        for rr in (r - 1, r + 1):
            if 0 <= rr < len(ROWS) and c < len(ROWS[rr]):
                near.append(ROWS[rr][c])
        pick = rng.choice([n for n in near if n.isalpha()] or near)
        return pick.upper() if ch.isupper() else pick
    return None


def rng_for(seed, text):
    h = hashlib.sha256(f"{seed}\0{text}".encode()).digest()
    return random.Random(int.from_bytes(h[:8], "big"))


def interval(rng, mean):
    """A lognormal interval whose mean is `mean`."""
    mu = math.log(mean) - SIGMA ** 2 / 2
    return rng.lognormvariate(mu, SIGMA)


def schedule(text, seed=0, typo=False, enter=True):
    """[(seconds before the press, chord, dwell seconds)] for one line."""
    rng = rng_for(seed, text)
    wpm = rng.uniform(*WPM)
    mean = 60 / (wpm * 5)
    where = None
    if typo:
        letters = [i for i, c in enumerate(text) if c.isalpha() and 2 < i < len(text) - 2]
        where = rng.choice(letters) if letters else None
    out = []
    prev = ""
    for i, ch in enumerate(text):
        gap = interval(rng, mean)
        if prev == " ":
            gap *= SPACE_EXTRA
        if len(keys_for(ch)) > 1:
            gap *= SHIFT_EXTRA
        if i == where:
            wrong = neighbour(ch, rng)
            if wrong:
                out.append((gap, keys_for(wrong), interval(rng, DWELL_S)))
                out.append((rng.uniform(*TYPO_BEAT_S), ("backspace",), interval(rng, DWELL_S)))
                gap = interval(rng, mean)
        out.append((gap, keys_for(ch), interval(rng, DWELL_S)))
        prev = ch
    if enter:
        out.append((rng.uniform(*ENTER_PAUSE_S), ("ret",), interval(rng, DWELL_S)))
    return out


def typed(sched):
    """The text a schedule leaves on the line, Enter as a newline."""
    out = []
    names = {v: k for k, v in NAMES.items()}
    shifted = {v: k for k, v in SHIFTED.items()}
    for _, chord, _ in sched:
        if chord == ("backspace",):
            out.pop()
        elif chord == ("ret",):
            out.append("\n")
        elif chord[0] == "shift":
            k = chord[1]
            out.append(k.upper() if len(k) == 1 and k.isalpha() else shifted.get(k, "?"))
        else:
            k = chord[0]
            out.append(k if len(k) == 1 else names.get(k, "?"))
    return "".join(out)


def play(q, sched, sleep=time.sleep):
    """Send a schedule to the VM: each chord down in order, up in reverse."""
    for gap, chord, dwell in sched:
        sleep(gap)
        for k in chord:
            q._event(k, True)
        sleep(dwell)
        for k in reversed(chord):
            q._event(k, False)


def settled(q, out, secs, most, poll=0.25):
    """Wait until two screendumps `secs` apart are the same, at most `most`
    seconds; whether the screen settled."""
    a, b = Path(out) / ".idle-a.ppm", Path(out) / ".idle-b.ppm"
    end = time.time() + most
    q.cmd("screendump", filename=str(a))
    while time.time() < end:
        time.sleep(secs)
        q.cmd("screendump", filename=str(b))
        if a.read_bytes() == b.read_bytes():
            return True
        b.replace(a)
        time.sleep(poll)
    return False


def step(s, q, out, seed=0):
    """Take a typing step; None when `s` is not one, else whether it happened."""
    kind, _, arg = s.partition(":")
    if kind in ("human", "human-typo"):
        play(q, schedule(arg, seed, typo=kind == "human-typo"))
        return True
    if kind == "human-keys":
        play(q, [(interval(rng_for(seed, arg), 0.25), tuple(arg.split("+")), DWELL_S)])
        return True
    if kind == "idle":
        secs, _, most = arg.partition(":")
        ok = settled(q, out, float(secs), float(most or 600))
        print(f"  idle {secs}s: {'settled' if ok else 'NOT SETTLED'}", flush=True)
        return ok
    return None
