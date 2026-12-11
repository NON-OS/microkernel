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
"""Frame time for the showcase, from the lines the shell and the City print,
and the index the showcase writes. Pure: no QEMU, no clock."""

import glob
import json
import os
import re

from .lines import readings

# The line of the shell, when the image has its shell-frametime feature
# (capsule_desktop_shell/src/frametime.rs): frames so far, mean, total ms.
SHELL = re.compile(r"\[SHELL-FT\] frames=\s*(\d+) avg_ms=\s*(\d+) total=\s*(\d+)")


def shell_readings(log):
    """Every [SHELL-FT] line in `log` as (frames so far, ms painting)."""
    return [(int(n), int(total)) for n, _, total in SHELL.findall(log)]


# The City per-frame spread of its last 60 paints (capsule_city
# city/frametime.rs, frame_spread.rs).
FRAMES = re.compile(r"\[CITY-FRAMES\] last \d+ paints: p50_ms=(\d+) p99_ms=(\d+) max_ms=(\d+)")


def spread(log_before, log_after):
    """(p50, p99) ms of the newest [CITY-FRAMES] line said after `log_before`
    ends, or (None, None) when none was."""
    lines = FRAMES.findall(log_after[len(log_before):]) if log_after.startswith(log_before) else []
    if not lines:
        return None, None
    p50, p99, _ = lines[-1]
    return int(p50), int(p99)


def mean_ms(before, after):
    """Mean ms a frame took between two readings of (frames, total ms), or
    None when no frame was painted between them."""
    frames, ms = after[0] - before[0], after[1] - before[1]
    if frames <= 0 or ms < 0:
        return None
    return round(ms / frames, 2)


def frame_time(log_before, log_after):
    """The mean frame time of the screen from whichever line advanced while it was
    up, the City first: (source, ms) or (None, None). The lines carry
    totals, not single frames, so this is a mean, not a percentile."""
    for source, read in (("city", city_pairs), ("shell", shell_readings)):
        a, b = read(log_before), read(log_after)
        if a and b:
            ms = mean_ms(a[-1], b[-1])
            if ms is not None:
                return source, ms
    return None, None


def city_pairs(log):
    """The City [CITY-FT] readings as (paints so far, ms painting)."""
    return [(p, ms) for p, ms, _ in readings(log)]


def index(head, shots):
    """index.md: `head` (commit, image sha256, machine, command) as lines,
    then one row per shot (size, screen, file, frame-time source, mean ms,
    verdict)."""
    out = ["# City showcase", ""]
    out += [f"- {k}: `{v}`" for k, v in head]
    out += ["", "| size | screen | shot | frame time from | mean ms | p50 ms | p99 ms | 60 fps | verdict |",
            "|---|---|---|---|---|---|---|---|---|"]
    for s in shots:
        ms = "" if s["ms"] is None else f"{s['ms']}"
        fps = "" if s["ms"] is None else ("yes" if s["ms"] <= 1000 / 60 else "no")
        p50, p99 = s.get("p50"), s.get("p99")
        out.append(f"| {s['size']} | {s['screen']} | [{s['file']}]({s['file']}) | "
                   f"{s['source'] or 'no line'} | {ms} | {'' if p50 is None else p50} | "
                   f"{'' if p99 is None else p99} | {fps} | {s['verdict']} |")
    return "\n".join(out) + "\n"


def write_index(out_dir, head):
    """index.md in `out_dir` from every showcase-<size>.json there; the
    number of shots that failed their judge."""
    shots = []
    for path in sorted(glob.glob(os.path.join(out_dir, "showcase-*.json"))):
        with open(path) as f:
            shots += json.load(f)["shots"]
    with open(os.path.join(out_dir, "index.md"), "w") as f:
        f.write(index(head, shots))
    return sum(1 for s in shots if s["verdict"].startswith("FAILED"))
