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
"""The reference terminal of the vttest comparison: xterm built from its
pinned release and run under Xvfb, xterm_walk.py taking it through the
same walk as the NONOS core, and each screen read back from what xterm
printed of it, so neither terminal is read by a scraper of its own."""

import json
import os
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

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


def walk(pins, out, vttest, session):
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
