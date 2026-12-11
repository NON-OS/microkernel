# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Timings measured from a take, to the frame, for the speed shots.

A timing starts on the frame a step began (marks.tsv: the key press that
opens an app, or power-on at frame 0) and stops on another step mark, or
where the screen settles (`settle`: the first frame after the start from
which the picture stays still for SETTLE_S, by ffmpeg freezedetect), or on
the first frame of what opened (`first-frame`: the first frame whose
scene-change score against the one before passes SCENE, the window drawn;
for a screen that never holds still, as City does). The noise floor
ignores a blinking text cursor (a few hundred pixels change, far under the
floor) and catches a window drawing. A timing is frames over the take rate:
at 60 fps, 1/60 s steps, never rounded up.

The burned-in stopwatch (stopwatch()) counts from 0.00 at the start frame to
the measured time and holds there, drawn from the frame number alone, so the
clock on screen is the timing in the manifest."""

import json
import re
import subprocess
from pathlib import Path

SETTLE_S = 0.5
NOISE_DB = -50
SEARCH_S = 900
SCENE = 0.08


def settle(master, start, fps=60, search_s=SEARCH_S):
    """The first frame at or after `start` from which `master` holds still
    for SETTLE_S, as a frame of the master."""
    vf = f"trim=start_frame={start},setpts=PTS-STARTPTS,freezedetect=n={NOISE_DB}dB:d={SETTLE_S}"
    r = subprocess.run(["ffmpeg", "-hide_banner", "-nostdin", "-v", "info", "-t", str(search_s + start / fps),
                        "-i", str(master), "-vf", vf, "-an", "-f", "null", "-"],
                       capture_output=True, text=True)
    found = re.findall(r"freeze_start: ([0-9.]+)", r.stderr)
    if not found:
        raise ValueError(f"measure: the screen never settled within {search_s} s of frame {start}")
    return start + round(float(found[0]) * fps)


def first_frame(master, start, fps=60, search_s=SEARCH_S):
    """The first frame after `start` that differs from the one before it by
    more than SCENE, as a frame of the master."""
    vf = f"trim=start_frame={start + 1},setpts=PTS-STARTPTS,select='gt(scene\\,{SCENE})',showinfo"
    r = subprocess.run(["ffmpeg", "-hide_banner", "-nostdin", "-v", "info", "-t", str(search_s + start / fps),
                        "-i", str(master), "-vf", vf, "-frames:v", "1", "-an", "-f", "null", "-"],
                       capture_output=True, text=True)
    found = re.findall(r"pts_time:([0-9.]+)", r.stderr)
    if not found:
        raise ValueError(f"measure: nothing opened within {search_s} s of frame {start}")
    return start + 1 + round(float(found[0]) * fps)


RULES = {"settle": settle, "first-frame": first_frame}


def timing(take, start, stop, fps=60):
    """(start frame, stop frame) of a timing in a take folder; `stop` is a
    frame, "settle" or "first-frame". Measured points are kept in
    timings.json beside the master, keyed by rule and start, so a rebuild
    does not measure again."""
    if stop not in RULES:
        return start, int(stop)
    cache = Path(take) / "timings.json"
    known = json.loads(cache.read_text()) if cache.exists() else {}
    key = f"{stop}:{start}"
    if key not in known:
        known[key] = RULES[stop](Path(take) / "master.mkv", start, fps)
        cache.write_text(json.dumps(known, indent=1, sort_keys=True) + "\n")
    return start, known[key]


def stopwatch(label, first, start, stop, fps=60, speed=1):
    """drawtext text for a clock over a shot whose first frame is master
    frame `first`: LABEL then seconds and hundredths since `start`, held at
    the timing once `stop` is reached. In a time-lapse (`speed` N, every
    Nth frame shown) the clock still reads the true elapsed time, from the
    master frame each shown frame is, and says the speed, xN."""
    e = f"clip(n*{speed}+{first}-{start},0,{stop - start})"
    secs = f"%{{eif:trunc({e}/{fps}):d}}"
    cents = f"%{{eif:mod(trunc({e}*100/{fps}),100):d:2}}"
    lapse = f"   \u00d7{speed}" if speed > 1 else ""
    return f"{label.upper()}   {secs}.{cents} s{lapse}"


def seconds(start, stop, fps=60):
    return (stop - start) / fps
