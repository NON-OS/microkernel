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
"""A walk through a guest that waits for each page instead of guessing
its time: steps from a JSON list, each an action or a wait, and the time
of every wait counted from the action before it. A wait ends at the first
frame of the picture it waited for, read every POLL_S, so the time is that
of the guest, not of the poll.

A step is one of:
  {"click": [x, y]}             a left click at that pixel
  {"key": "ret"} or "ctrl+q"    a key chord, by QEMU key name
  {"type": "london"}            a key for each letter, digit or space
  {"wait": "pixel", "at": [x, y], "rgb": "fafafb", "timeout": s}
  {"wait": "change", "box": [x, y, w, h], "settle": s, "timeout": s}
                                with "title": [x, y, w, h], that box must
                                differ from the frame before too, so a
                                page counts only once its title is new
  {"press": "3584e4", "box": [x, y, w, h], "min": n, "timeout": s}
                                waits for n pixels near that colour, a
                                button that may sit anywhere in the box,
                                and clicks their centre
A wait with a "label" is a figure of the run; a wait that times out ends
the walk with the step it stopped on."""

from screen import differs, find

POLL_S = 0.1
NAMES = {" ": "spc", "-": "minus", ".": "dot"}


def keys(text):
    """The QEMU key of each character of `text`; ValueError on others."""
    out = []
    for c in text:
        if not (c.isascii() and (c.isalnum() or c in NAMES)) or c.isupper():
            raise ValueError(f"no key for {c!r} in {text!r}")
        out.append([NAMES.get(c, c)])
    return out


def wait(g, step, before):
    """Seconds from the start of the wait to the first frame of the awaited
    picture, or None at the timeout. `before` is the frame the action
    before it was sent on; a change is a box unlike it that then holds for
    `settle` seconds, so a flicker on the way is not taken. Both are judged
    by pixel count, up to `still` pixels (200) being no change."""
    start, run_from, last = g.now(), None, None
    while g.now() - start < step["timeout"]:
        t, frame = g.now(), g.frame()
        if step["wait"] == "press":
            n, centre = find(frame, step["press"], step["box"])
            if n >= step["min"]:
                g.found = centre
                return t - start
        elif step["wait"] == "pixel":
            (x, y), rgb = step["at"], bytes.fromhex(step["rgb"])
            parts = frame.split(b"\n", 3)
            at = 3 * (int(parts[1].split()[0]) * y + x)
            if parts[3][at:at + 3] == rgb:
                return t - start
        else:
            still = step.get("still", 200)
            new_title = "title" not in step or differs(frame, before, step["title"], still)
            if not new_title or not differs(frame, before, step["box"], still):
                last = None
            elif last is None or differs(frame, last, step["box"], still):
                last, run_from = frame, t
            elif t - run_from >= step["settle"]:
                return run_from - start
        g.sleep(POLL_S)
    return None


def run(g, walk, dims=(1280, 800)):
    """[(label, seconds)] of the labelled waits, and the index of the step a
    wait timed out on, or None when every step ran."""
    figures, before = [], g.frame()
    for i, step in enumerate(walk):
        if "press" in step:
            step = dict(step, wait="press")
        if "wait" in step:
            took = wait(g, step, before)
            if took is None:
                return figures, i
            if "label" in step:
                figures.append((step["label"], took))
            if step["wait"] == "press":
                before = g.frame()
                g.send(g.found, dims)
            continue
        before = g.frame()
        if "click" in step:
            g.send(tuple(step["click"]), dims)
        elif "key" in step:
            g.send(step["key"].split("+"), dims)
        else:
            for k in keys(step["type"]):
                g.send(k, dims)
    return figures, None


SCREEN = [0, 0, 1280, 800]


def app(name, search):
    """The steps that start one application from the overview and close it:
    Super, its name typed, Return, a wait for its window to hold for 2 s,
    timed as `<name> start`, then Alt+F4 and a wait for the desktop."""
    held = lambda settle, timeout: {"wait": "change", "box": SCREEN, "settle": settle, "timeout": timeout}
    return [{"key": "meta_l"}, held(1, 30), {"type": search}, held(1, 30),
            {"key": "ret"}, dict(held(2, 60), label=f"{name} start"), {"key": "alt+f4"}, held(2, 30)]
