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
"""The serial lines of the probe read, and the median over boots.

capsule_records prints `[RECORD] <name> <value> <unit> n=<count>`, with
` p50=<v> p99=<v> max=<v>` where a figure has a spread,
`[RECORD] <name> skipped <why>` for a figure not taken, and `[RECORD] done`
last (userland/capsule_records/src/stats.rs). The serial console carries
the lines of every capsule, so a line is read from where `[RECORD]` starts on it.
The Linux start comes from the kernel `[LAUNCH]` lines instead (launch.py),
and stands in place of the probe line that says it skipped it."""

import re
from statistics import median

from nonos_records import launch

TAG = "[RECORD]"
DONE = "[RECORD] done"
FIGURE = re.compile(r"\[RECORD\] (\S+) ([0-9.]+) (\S+) n=(\d+)"
                    r"(?: p50=([0-9.]+) p99=([0-9.]+) max=([0-9.]+))?\s*$")
SKIPPED = re.compile(r"\[RECORD\] (\S+) skipped (.*?)\s*$")
# The line of the kernel when the data volume is held in RAM (a live boot):
# the storage figures then measure no disk (src/fs/blockfs_volume/session.rs).
IN_MEMORY = "volume is in memory"
SPREAD = ("p50", "p99", "max")


def record_lines(text):
    """The `[RECORD]` lines, each from its tag, up to and with `done`; and
    whether `done` came."""
    out = []
    for raw in text.splitlines():
        at = raw.find(TAG)
        if at < 0:
            continue
        line = raw[at:].rstrip()
        out.append(line)
        if line == DONE:
            return out, True
    return out, False


def parse(text):
    """The serial text of one boot: its lines, figures, skips and whether the
    data volume was in memory."""
    lines, done = record_lines(text)
    figures, skipped = {}, {}
    for line in lines:
        s = SKIPPED.match(line)
        if s:
            skipped[s.group(1)] = s.group(2)
            continue
        m = FIGURE.match(line)
        if not m:
            continue
        name, value, unit, n = m.group(1), float(m.group(2)), m.group(3), int(m.group(4))
        fig = {"value": value, "unit": unit, "n": n}
        if m.group(5) is not None:
            fig.update(zip(SPREAD, map(float, m.group(5, 6, 7))))
        figures[name] = fig
    linux = launch.figure(text)
    if linux:
        figures[launch.FIGURE] = linux
        skipped.pop(launch.FIGURE, None)
    figures.update(launch.starts(text))
    return {"done": done, "lines": lines, "figures": figures, "skipped": skipped,
            "volume_in_memory": IN_MEMORY in text, "launches": launch.ended(text)}


def summarize(boots):
    """Each figure median over the boots that took it, of its value and of
    each spread figure every one of those boots gave; and each figure no
    boot took, with every reason given for it."""
    names = sorted({n for b in boots for n in b["figures"]})
    records = {}
    for name in names:
        took = [b["figures"][name] for b in boots if name in b["figures"]]
        rec = {"unit": took[0]["unit"], "runs": len(took),
               "value": median(f["value"] for f in took)}
        for key in SPREAD:
            if all(key in f for f in took):
                rec[key] = median(f[key] for f in took)
        records[name] = rec
    skipped = {}
    for b in boots:
        for name, why in b["skipped"].items():
            if name not in records:
                skipped.setdefault(name, [])
                if why not in skipped[name]:
                    skipped[name].append(why)
    return records, skipped
