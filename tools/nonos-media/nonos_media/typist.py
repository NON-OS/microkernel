# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Typing into a VM at a typing pace, as key presses: nothing is pasted.

A line is turned into a schedule first (schedule()), from a seed, so the
same scene types the same way on every take and the timing can be tested:

- a speed drawn once per line between 45 and 75 words a minute (five
  characters a word), so lines differ as a person's do and none reaches
  the 60 to 90 a fast typist tops out at; between keys a lognormal interval
  around it (sigma SIGMA), each key held a short lognormal dwell;
- a longer interval after a space and before a shifted character;
- a pause before Enter, and none after
  it (the scene waits on the output, `idle:`);
- at most one typo: on a line typed with `typed-slip:` always, and on about
  one `typed:` line in TYPO_EVERY, drawn from the seed: a neighbour key on
  the QWERTY layout, a beat, a backspace, the right key.

play() sends the schedule as QMP key events, each key down then up, with
the intervals slept between. The VM sees keyboard input and nothing else.

Steps a scene may take for it (capture.py):

    typed:TEXT         type TEXT at a typing pace, then Enter
    typed-slip:TEXT    the same, with the one typo
    wrote:TEXT         a line written into a document, typed as typed: is;
                       it shows no output to read (pace.py)
    keyed:A+B          one chord, at the same pace (a tmux prefix, Ctrl+C)
    idle:SECS[:MAX]    wait until the screen holds still for SECS (at most
                       MAX seconds)
    read:WORDS         the pause of a person reading WORDS words just shown,
                       at READ_WPM, longer for more text (reading())
"""

import hashlib
import math
import random
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "userland/capsule_install/e2e"))
from qmp import NAMES, SHIFTED, keys_for  # noqa: E402

WPM = (45, 75)
# The most a person types, as a line's whole pace: no line may go faster.
TOP_WPM = 90
TYPO_EVERY = 6
READ_WPM = 230
READ_BASE_S = 0.8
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
    typo = typo or rng.random() < 1 / TYPO_EVERY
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


def reading(words, seed=0):
    """Seconds a person takes to read `words` words just shown: a beat to look,
    then READ_WPM, a little uneven from the seed."""
    rng = rng_for(seed, f"read {words}")
    return (READ_BASE_S + words * 60 / READ_WPM) * rng.uniform(0.9, 1.15)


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
    if kind in ("typed", "typed-slip", "wrote"):
        play(q, schedule(arg, seed, typo=kind == "typed-slip"))
        return True
    if kind == "keyed":
        play(q, [(interval(rng_for(seed, arg), 0.25), tuple(arg.split("+")), DWELL_S)])
        return True
    if kind == "read":
        time.sleep(reading(int(arg), seed))
        return True
    if kind == "idle":
        secs, _, most = arg.partition(":")
        ok = settled(q, out, float(secs), float(most or 600))
        print(f"  idle {secs}s: {'settled' if ok else 'NOT SETTLED'}", flush=True)
        return ok
    return None
