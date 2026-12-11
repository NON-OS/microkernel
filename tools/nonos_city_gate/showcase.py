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
"""The showcase: the desktop, the City with its Agora and receipt panels,
then each base app opened from the Terminal by its name, one screendump each.
Every shot is judged non-uniform (shots.judge) and carries the mean frame
time of the line that advanced while it was up (showcase_lines). With
--frame-trace the frame trace of the compositor is turned on first (its chord,
Ctrl+Alt+Shift+F), and the frames that showed input are kept beside the
shots as ftrace-input-<size>.txt, their spread in the JSON (latency.py)."""

import os
import time

from .input_lines import LINE, spread as input_spread
from .lines import readings
from .qmp import Qmp
from .run import DESKTOP, OFFER, OFFER_WAIT, City
from .shots import judge
from .showcase_apps import SIZES, screens, stored, text_size_steps
from .showcase_lines import frame_time, spread

# (screen, steps): a step is ("key", chord), ("open", label) typed in a
# Terminal brought up with Ctrl+`, or ("city",) to wait for its first frame.
# The City opens first, from the desktop, as the frame-rate gate opens it
# (run.py): opened after other apps, its Terminal keys went to them.
SCREENS = [
    ("desktop", []),
    ("city", [("open", "city"), ("city",)]),
    ("agora", [("key", "a")]),
    ("receipt", [("key", "a"), ("key", "k")]),
    ("terminal", [("key", "ctrl+grave_accent")]),
    ("files", [("open", "files")]),
    ("browser", [("open", "browser")]),
    ("settings", [("open", "settings")]),
    ("processes", [("open", "processes")]),
    ("wallet", [("open", "wallet")]),
]


class Desktop(City):
    """A booted image at its desktop, the welcome closed, nothing opened."""

    def open(self):
        serial = self.serial
        ready = lambda t: os.path.exists(self.qmp_path) and "[NONOS]" in t
        serial.wait(ready, 2, 600, "the first serial line")
        time.sleep(8)
        self.qmp = Qmp(self.qmp_path)
        serial.wait(lambda t: DESKTOP in t, 6, 200, "the desktop")
        serial.until(OFFER, OFFER_WAIT)
        time.sleep(self.args.settle)
        self.qmp.key("esc", 5)
        self.qmp.key("esc", 8)
        return self


def step(desk, s):
    if s[0] == "key":
        desk.qmp.key(s[1], 4)
    elif s[0] == "open":
        desk.qmp.key("ctrl+grave_accent", 4)
        desk.qmp.type(s[1])
        desk.qmp.key("ret", 8)
    elif s[0] == "city":
        desk.serial.wait(lambda t: readings(t), 10, 120, "the City's first [CITY-FT] line")
    elif s[0] == "stored":
        desk.serial.wait(lambda t: stored(t, s[1]), 2, 30, f"Settings' text size step {s[1]} line")


def run_showcase(args):
    out_dir = os.path.abspath(args.out)
    os.makedirs(out_dir, exist_ok=True)
    args.out = os.path.join(out_dir, f"showcase-{args.size}.json")
    shots = []
    with Desktop(args) as desk:
        if args.frame_trace:
            desk.qmp.key("ctrl+alt+shift+f", 3)
        try:
            size = SIZES[args.text_size]
            if size is not None:
                shots.append(shoot(desk, args, out_dir, f"text-size-{args.text_size}", text_size_steps(size)))
            for screen, steps in screens(args.apps) if args.apps else SCREENS:
                shots.append(shoot(desk, args, out_dir, screen, steps))
        finally:
            out = {"size": args.size, "shots": shots}
            if args.frame_trace:
                log = desk.serial.text()
                lines = [l for l in log.splitlines() if LINE.search(l)]
                with open(os.path.join(out_dir, f"ftrace-input-{args.size}.txt"), "w") as f:
                    f.write("".join(l + "\n" for l in lines))
                out["input"] = input_spread(log) if lines else None
        return desk.keep(out, "-F")


def shoot(desk, args, out_dir, screen, steps):
    """One screen: its steps, a shot and its verdict. A step that does not
    come about (a frame never reached) is the failure of the shot, said and kept,
    and the next screen is still shot."""
    for s in steps:
        try:
            step(desk, s)
        except RuntimeError as e:
            why = f"FAILED: step {' '.join(str(p) for p in s)}: {e}"
            print(f"[SHOWCASE] {args.size} {screen}: {why}", flush=True)
            return {"size": args.size, "screen": screen, "file": "", "source": None, "ms": None,
                    "p50": None, "p99": None, "verdict": why}
    time.sleep(args.warm)
    before = desk.serial.text()
    time.sleep(args.window)
    name = f"{screen}-{args.size}.png"
    path = os.path.join(out_dir, name)
    desk.qmp.cmd("screendump", {"filename": path, "format": "png"})
    try:
        judge(path)
        verdict = "shows a picture"
    except RuntimeError as e:
        verdict = f"FAILED: {e}"
    after = desk.serial.text()
    source, ms = frame_time(before, after)
    p50, p99 = spread(before, after)
    print(f"[SHOWCASE] {args.size} {screen}: {verdict}; frame {ms if ms is not None else '-'} ms "
          f"from {source or 'no line'}, p50 {p50} p99 {p99}", flush=True)
    return {"size": args.size, "screen": screen, "file": name, "source": source,
            "ms": ms, "p50": p50, "p99": p99, "verdict": verdict}
