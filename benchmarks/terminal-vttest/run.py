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
"""The vttest run of CMP-TRM for the NONOS terminal core: vttest built from
its pinned release, nonos_vt as its terminal (vt-session), the fixed walk
of drive.py, every screen saved as text. The screens are what another
terminal's screens, walked the same way, are compared with.

    bash benchmarks/terminal-vttest/fetch_pins.sh PINS
    python3 benchmarks/terminal-vttest/run.py --pins PINS"""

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

import drive  # noqa: E402

RELEASE = "vttest-20251205"
XTERM = "xterm-414"
# xterm prints its screen as plain text to the file, closed after each
# print and ended with a form feed, so one print is one screen, the whole
# screen (printerExtent), not only the scrolling region a test has set.
# c132 lets vttest switch it to 132 columns, as the walk asks of every
# terminal.
XTERM_RESOURCES = ("*c132: true", "*printerExtent: true", "*printerCommand: cat >> {out}/xterm-print.txt", "*printerAutoClose: true",
                   "*printerFormFeed: true", "*printAttributes: 0", "*printNewLine: true")


def split_prints(text, order):
    """{(test, n): screen} from xterm's print file; `order` lists each
    screen of the walk as (test, n, printed), and only those printed take
    a print, in turn, so a print xterm never wrote is absent rather than
    filled from the next one."""
    prints, got, i = text.split("\f"), {}, 0
    for test, n, printed in order:
        if printed and i < len(prints) - 1:
            got[(test, n)] = prints[i].rstrip("\n")
            i += 1
    return got


def xterm_walk(pins, out, vttest, session):
    """Build xterm, run the walk in it under Xvfb; {(test, n): screen}."""
    src = os.path.join(out, XTERM)
    shutil.rmtree(src, ignore_errors=True)
    shutil.copytree(os.path.join(pins, XTERM), src)
    with open(os.path.join(out, "build.log"), "a") as log:
        for argv in (["./configure"], ["make"]):
            subprocess.run(argv, cwd=src, check=True, stdout=log, stderr=subprocess.STDOUT)
    for name in ("xterm-print.txt", "xterm-walk.json"):
        if os.path.exists(os.path.join(out, name)):
            os.remove(os.path.join(out, name))
    xrm = [x for r in XTERM_RESOURCES for x in ("-xrm", r.format(out=out))]
    subprocess.run(["xvfb-run", "-a", os.path.join(src, "xterm"), "-geometry", "80x24", *xrm, "-e",
                    sys.executable, os.path.join(HERE, "xterm_walk.py"), vttest, session, out],
                   check=False, timeout=3600)
    with open(os.path.join(out, "xterm-walk.json")) as f:
        walk = json.load(f)
    with open(os.path.join(out, "xterm-print.txt"), errors="replace") as f:
        return split_prints(f.read(), walk["order"]), walk["counts"]


def build(pins, out):
    """vttest and vt-session, built into OUT; their output to OUT/build.log."""
    src = os.path.join(out, RELEASE)
    shutil.rmtree(src, ignore_errors=True)
    shutil.copytree(os.path.join(pins, RELEASE), src)
    env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(out, "cargo"))
    with open(os.path.join(out, "build.log"), "w") as log:
        for argv, cwd in ((["./configure"], src), (["make"], src),
                          (["cargo", "build", "--release", "--locked", "--manifest-path",
                            os.path.join(HERE, "Cargo.toml")], HERE)):
            subprocess.run(argv, cwd=cwd, check=True, stdout=log, stderr=subprocess.STDOUT, env=env)
    return os.path.join(src, "vttest"), os.path.join(out, "cargo", "release", "vt-session")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--terminal", choices=("nonos", "xterm"), default="nonos")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "terminal-vttest"))
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    os.makedirs(out, exist_ok=True)
    vttest, session = build(os.path.abspath(a.pins), out)
    screens = os.path.join(out, "screens")
    shutil.rmtree(screens, ignore_errors=True)
    os.makedirs(screens)

    def save(test, n, text):
        name = f"{n:03d}" if isinstance(n, int) else n
        with open(os.path.join(screens, f"t{test:02d}-{name}.txt"), "w") as f:
            f.write(text + "\n")

    if a.terminal == "xterm":
        got, counts = xterm_walk(os.path.abspath(a.pins), out, vttest, session)
        for (test, n), text in got.items():
            save(test, n, text)
    else:
        counts = drive.walk(vttest, session, save)
    rows = ["| Test | Screens |", "|---|---|"] + [f"| {t} | {n} |" for t, n in counts.items()]
    head = (f"- date: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}\n- vttest: {RELEASE}\n"
            f"- terminal: {'xterm 414 under Xvfb' if a.terminal == 'xterm' else 'nonos_vt through vt-session'}, 80 by 24\n")
    with open(os.path.join(out, "summary.md"), "w") as f:
        f.write(f"# CMP-TRM vttest walk\n\n{head}\n" + "\n".join(rows) + "\n")
    print(head + "\n" + "\n".join(rows))


if __name__ == "__main__":
    main()
