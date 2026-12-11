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


# The frame trace of the compositor (compositor frame_pacer/trace/line.rs): one
# row a frame, frame,ready,wake,damage,composite,flip,total,rects,pixels in ns.
TRACE = re.compile(r"\[FTRACE\] \d+,\d*,\d*,\d+,\d+,\d+,(\d+),\d+,\d+")


def traced_ms(log):
    """The total of each traced frame in `log`, in ms."""
    return [int(t) / 1e6 for t in TRACE.findall(log)]


def said(log_before, log_after):
    """What `log_after` says past the end of `log_before`."""
    return log_after[len(log_before):] if log_after.startswith(log_before) else ""


def spread(log_before, log_after, city=True):
    """(p50, p99) ms of the newest [CITY-FRAMES] line said after `log_before`
    ends (only on a City screen), else of the compositor traced frames
    then, nearest rank; or (None, None) when there were neither."""
    lines = FRAMES.findall(said(log_before, log_after)) if city else []
    if lines:
        p50, p99, _ = lines[-1]
        return int(p50), int(p99)
    ms = sorted(traced_ms(said(log_before, log_after)))
    if not ms:
        return None, None
    rank = lambda pct: round(ms[max(1, -(-len(ms) * pct // 100)) - 1], 2)
    return rank(50), rank(99)


def mean_ms(before, after):
    """Mean ms a frame took between two readings of (frames, total ms), or
    None when no frame was painted between them."""
    frames, ms = after[0] - before[0], after[1] - before[1]
    if frames <= 0 or ms < 0:
        return None
    return round(ms / frames, 2)


def frame_time(log_before, log_after, city=True):
    """The mean frame time of the screen from whichever line advanced while it was
    up, the City first (only on a City screen: behind an app it still
    paints), else the traced frames of the compositor: (source, ms) or (None,
    None). The lines carry totals, so this is a mean."""
    for source, read in (("city", city_pairs), ("shell", shell_readings))[0 if city else 1:]:
        a, b = read(log_before), read(log_after)
        if a and b:
            ms = mean_ms(a[-1], b[-1])
            if ms is not None:
                return source, ms
    traced = traced_ms(said(log_before, log_after))
    if traced:
        return "compositor", round(sum(traced) / len(traced), 2)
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
    if not shots:
        raise RuntimeError(f"no showcase shot in {out_dir}: nothing was judged")
    with open(os.path.join(out_dir, "index.md"), "w") as f:
        f.write(index(head, shots))
    return sum(1 for s in shots if s["verdict"].startswith("FAILED"))
