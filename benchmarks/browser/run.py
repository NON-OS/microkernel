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
"""The CMP-BRW run on one machine: each browser loads each page as many
times as asked, cold each time, and the page reports the browser's own
load end and first contentful paint to the local page server. The lines,
the facts and summary.md go to OUT.

    bash benchmarks/browser/fetch_pins.sh PINS
    python3 benchmarks/browser/run.py --pins PINS [--loads 10]"""

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import browsers  # noqa: E402
import pages  # noqa: E402
from server import Server  # noqa: E402

LINE = re.compile(r"^BRW (\w+) (\w+) (?:load_ms=(\d+(?:\.\d+)?) fcp_ms=(-?\d+(?:\.\d+)?)|FAIL)")


def spread(v):
    v = sorted(v)
    return f"{v[len(v) // 2]:.0f} ({v[0]:.0f}-{v[-1]:.0f})" if v else "none"


def table(lines):
    """Per browser and page: load end and first paint, median and range,
    in ms; a load that never reported is counted, never dropped."""
    rows = {}
    for line in lines:
        if m := LINE.match(line):
            r = rows.setdefault((m[1], m[2]), ([], [], [0]))
            if m[3] is None:
                r[2][0] += 1
                continue
            r[0].append(float(m[3]))
            if float(m[4]) >= 0:
                r[1].append(float(m[4]))
    out = ["| Browser | Page | Loads | Load end ms, median (range) | First paint ms, median (range) | Failed |",
           "|---|---|---|---|---|---|"]
    for (b, p), (load, fcp, failed) in sorted(rows.items()):
        out.append(f"| {b} | {p} | {len(load)} | {spread(load)} | {spread(fcp)} | {failed[0]} |")
    return "\n".join(out) + "\n"


def one(srv, browser, pins, page, timeout):
    profile = tempfile.mkdtemp(prefix=f"{browser}-")
    url = f"http://127.0.0.1:{srv.port}/page/{page}"
    p = subprocess.Popen(browsers.command(browser, pins, profile, url),
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        got = srv.wait(page, timeout, alive=lambda: p.poll() is None)
        code = p.poll()
    finally:
        browsers.stop(p)
        shutil.rmtree(profile, ignore_errors=True)
    if got is None and code is not None:
        return f"BRW {browser} {page} FAIL the browser exited with {code} before it reported"
    if got is None:
        return f"BRW {browser} {page} FAIL no report within {timeout} s"
    return f"BRW {browser} {page} load_ms={got[0]:.1f} fcp_ms={got[1]:.1f}"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--browsers", default="firefox,chromium")
    ap.add_argument("--loads", type=int, default=10)
    ap.add_argument("--timeout", type=int, default=30, help="seconds a load may take to report")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "browser"))
    a = ap.parse_args()
    out, pins = os.path.abspath(a.out), os.path.abspath(a.pins)
    os.makedirs(out, exist_ok=True)
    chosen = a.browsers.split(",")
    facts = {"date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
             "commit": subprocess.run(["git", "-C", ROOT, "rev-parse", "HEAD"], capture_output=True,
                                      text=True).stdout.strip(),
             **{b: browsers.version(b, pins) for b in chosen},
             "screen": "x".join(map(str, browsers.SIZE)), "loads": a.loads}
    srv, lines = Server(), []
    with open(os.path.join(out, "brw.log"), "w") as log:
        for i in range(a.loads):
            for browser in chosen:
                for page in pages.PAGES:
                    line = one(srv, browser, pins, page, a.timeout)
                    print(line, flush=True)
                    log.write(line + "\n")
                    lines.append(line)
    srv.close()
    head = "".join(f"- {k}: {v}\n" for k, v in facts.items())
    with open(os.path.join(out, "summary.md"), "w") as f:
        f.write(f"# CMP-BRW run\n\n{head}\n{table(lines)}")
    print(head + "\n" + table(lines))


if __name__ == "__main__":
    main()
