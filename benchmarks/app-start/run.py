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
"""The CMP-APP run on GNOME: the pinned image booted fresh for each
repetition and walked through a steps file (walk.py) that waits for each
page, every labelled wait a figure. The summary gives each figure's median
and range over the repetitions and counts a walk that stopped; a stopped
walk leaves the frame it stopped on.

    bash benchmarks/app-start/fetch_pins.sh PINS
    python3 benchmarks/app-start/run.py --pins PINS [--walk setup.json] [--reps 5]"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import apps as app_steps  # noqa: E402
import guest  # noqa: E402
import walk  # noqa: E402
from screen import png  # noqa: E402


def table(runs, reps):
    """Per label in walk order: the runs that reached it, median and range."""
    order, got = [], {}
    for figures, _ in runs:
        for label, s in figures:
            if label not in got:
                order.append(label)
            got.setdefault(label, []).append(s)
    out = ["| Step | Runs | Seconds, median (range) |", "|---|---|---|"]
    for label in order:
        v = sorted(got[label])
        out.append(f"| {label} | {len(v)} of {reps} | {v[len(v) // 2]:.2f} ({v[0]:.2f}-{v[-1]:.2f}) |")
    stopped = [f"repetition {i + 1}: {why}" for i, (_, stops) in enumerate(runs) for why in stops]
    return "\n".join(out) + "\n" + "".join(f"\n- {s}" for s in stopped) + "\n"


def one(a, steps, apps, out):
    """One fresh boot walked through `steps`, then each of `apps` in turn:
    (figures, why each walk that stopped stopped). An application that
    does not start stops its own walk only, with its frame kept; Escape
    twice clears what it left open before the next."""
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    p, sock = guest.boot(a.qemu, a.pins, out)
    try:
        time.sleep(2)
        g = guest.Guest(sock, out)
        figures, stopped = walk.run(g, steps)
        if stopped is not None:
            with open(os.path.join(out, f"stopped-at-{stopped}.png"), "wb") as f:
                f.write(png(g.frame()))
            return figures, [f"setup stopped at step {stopped}"]
        stops = []
        for name, search, still in apps:
            got, at = walk.run(g, app_steps.steps(name, search, still))
            figures += got
            if at is not None:
                with open(os.path.join(out, f"stopped-{search.replace(' ', '-')}-{at}.png"), "wb") as f:
                    f.write(png(g.frame()))
                stops.append(f"{name} stopped at step {at}")
                # Leave the overview, and close the application if it opened.
                for k in [["esc"], ["esc"]] + ([["alt", "f4"]] if at >= app_steps.OPENED else []):
                    g.send(k, (1280, 800))
                    g.sleep(1.5)
        return figures, stops
    finally:
        guest.stop(p, sock)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--walk", default=os.path.join(HERE, "setup.json"))
    ap.add_argument("--apps", default=os.path.join(HERE, "apps.json"), help="none to time setup alone")
    ap.add_argument("--reps", type=int, default=5)
    ap.add_argument("--qemu", default="qemu-system-x86_64")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "app-start"))
    a = ap.parse_args(argv)
    a.pins, out = os.path.abspath(a.pins), os.path.abspath(a.out)
    with open(a.walk) as f:
        steps = json.load(f)
    apps = []
    if a.apps != "none":
        with open(a.apps) as f:
            apps = [(x["name"], x["search"], x.get("still", 200)) for x in json.load(f)]
    head = (f"- commit: {subprocess.run(['git', '-C', ROOT, 'rev-parse', 'HEAD'], capture_output=True, text=True).stdout.strip()}\n"
            f"- date: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}\n- image: {guest.ISO}\n"
            f"- walk: {os.path.basename(a.walk)}, then {len(apps)} applications\n- accelerator: {' '.join(guest.machine.accel())}\n")
    runs = []
    for i in range(a.reps):
        runs.append(one(a, steps, apps, os.path.join(out, f"run-{i}")))
        print(f"app-start: repetition {i + 1}: {runs[-1]}", flush=True)
        # Written after each repetition, so a stopped run keeps its table.
        with open(os.path.join(out, "summary.md"), "w") as f:
            f.write(f"# CMP-APP run\n\n{head}\n{table(runs, a.reps)}")
    print(table(runs, a.reps))
    if any(stops for _, stops in runs):
        sys.exit("app-start: a walk stopped; see summary.md")


if __name__ == "__main__":
    main()
