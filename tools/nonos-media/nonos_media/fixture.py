# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Stand-in takes for the host tests: a capture folder as capture.py
leaves one (master.mkv in FFV1, marks.tsv), made from ffmpeg test
patterns instead of a boot, and a short sound. No image, no QEMU."""

import subprocess
from pathlib import Path

from . import presets
from .capture import sha256


def take(folder, size=(640, 360), fps=60, seconds=3, pattern="testsrc2", steps=("boot", "shot:desktop", "end")):
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    src = f"{pattern}=s={size[0]}x{size[1]}:r={fps}:d={seconds}"
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i", src, *presets.master(),
                    *presets.STRIP, str(folder / "master.mkv")], check=True)
    total = fps * seconds
    rows = [f"{round(i * (total - 1) / max(1, len(steps) - 1))}\t{s}" for i, s in enumerate(steps)]
    (folder / "marks.tsv").write_text("frame\tstep\n" + "\n".join(rows) + "\n")
    return sha256(folder / "master.mkv")


def tone(path, seconds=3, freq=220):
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i",
                    f"sine=f={freq}:d={seconds}:sample_rate=48000", "-ac", "2", "-c:a", "pcm_s24le",
                    *presets.BITEXACT, *presets.STRIP, str(path)], check=True)
    return sha256(path)


def settling_take(folder, moving_s=1, still_s=3, size=(640, 360), fps=60):
    """A take that moves for `moving_s` then holds one picture: an app
    drawing its window, then done. Its steps: start at 0, end at the end."""
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    w, h = size
    graph = (f"testsrc2=s={w}x{h}:r={fps}:d={moving_s}[a];color=c=0x0A0B0D:s={w}x{h}:r={fps}:d={still_s}[b];"
             "[a][b]concat=n=2:v=1:a=0[out]")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-filter_complex", graph, "-map", "[out]", *presets.master(),
                    *presets.STRIP, str(folder / "master.mkv")], check=True)
    total = (moving_s + still_s) * fps
    (folder / "marks.tsv").write_text(f"frame\tstep\n0\tkey:ctrl+alt+t\n{total - 1}\tend\n")
    return sha256(folder / "master.mkv")
