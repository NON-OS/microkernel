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

"""The run: every URL collect.py names, asked four at a time, each judged
against its pin, and the ones that do not hold named. It exits 1 when a
file is gone or not its pinned size, 2 when only servers did not answer."""

import argparse
import json
from concurrent.futures import ThreadPoolExecutor

from . import collect, probe

JOBS = 4


def judged(want, seen) -> str:
    """"" when `seen` is what `want` pins, else why not, in a few words: a
    word "busy" or "no answer" first when the server, not the file, failed."""
    if seen.status == 0:
        return f"no answer: {seen.why}"
    if seen.status in probe.BUSY:
        return f"busy ({seen.status})"
    if seen.status in (404, 410):
        return f"gone ({seen.status})"
    if seen.status not in (200, 206):
        return f"answered {seen.status}"
    if want.size is not None and seen.size is not None and seen.size != want.size:
        return f"{seen.size} bytes, the tree pins {want.size}"
    return ""


def run(wants, ask=probe.probe, jobs=JOBS) -> list:
    """[(want, seen, problem)] in the order of `wants`."""
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        seen = list(pool.map(lambda w: ask(w.url), wants))
    return [(w, s, judged(w, s)) for w, s in zip(wants, seen)]


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="nonos-fetch-reach", description=__doc__.splitlines()[0])
    ap.add_argument("--only", choices=sorted(collect.COLLECTORS), help="ask one kind of pin alone")
    ap.add_argument("--json", help="write every answer here")
    a = ap.parse_args(argv)
    rows = run(collect.wanted(a.only))
    bad = [r for r in rows if r[2]]
    moved = [r for r in rows if r[1].moved and not r[2]]
    for w, s, why in bad:
        print(f"fetch-reach: {why}: {w.url} (pinned in {w.where})")
    for w, s, _ in moved:
        print(f"fetch-reach: moved for good to {s.moved}: {w.url} (pinned in {w.where})")
    print(f"fetch-reach: {len(rows) - len(bad)} of {len(rows)} answer as pinned"
          + (f", {len(moved)} of them through a permanent redirect" if moved else ""))
    if a.json:
        with open(a.json, "w") as f:
            json.dump([{"url": w.url, "kind": w.kind, "where": w.where, "size": w.size, "status": s.status,
                        "got": s.size, "moved": s.moved, "problem": why} for w, s, why in rows], f, indent=1)
    # 1: a file is gone or not its pinned size; 2: only servers that did not
    # answer, which a later run may find again.
    if any(not why.startswith(("busy", "no answer")) for _, _, why in bad):
        return 1
    return 2 if bad else 0
