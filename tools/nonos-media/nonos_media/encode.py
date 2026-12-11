# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""From an edit master to what the website and the platforms get: one web
encode per codec and raster (presets.web), a poster frame per film, each
cleaned (clean.py) and checked (meta.check) before it counts as made. A
burned-caption version runs the captions through the subtitles filter
first (captions.py writes the ASS file in the brand face)."""

import subprocess
from pathlib import Path

from . import clean, meta, presets


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"encode: ffmpeg failed: {r.stderr.strip()[-600:]}")


def web(src, out, codec, raster, title, licence, fps=60, audio=True, burn=None, fonts=None, work=None):
    """One web file; the fields it was cleaned of. With `burn`, an ASS
    file drawn into the picture before the encode."""
    out = Path(out)
    work = Path(work or out.parent)
    log = str(work / f"{out.stem}.pass")
    cmds = presets.web(codec, raster, src, out, fps, audio, log, meta.tags(title, licence))
    if burn:
        sub = f"subtitles=filename='{burn}'" + (f":fontsdir='{fonts}'" if fonts else "")
        for c in cmds:
            i = c.index("-vf")
            c[i + 1] = sub + "," + c[i + 1]
    for c in cmds:
        run(c)
    for p in work.glob(f"{out.stem}.pass*"):
        p.unlink()
    taken = clean.clean(out)
    left = meta.check(out)
    if left:
        raise RuntimeError(f"encode: {out.name} still carries {left}")
    return taken


def poster(src, out, frame):
    """Frame `frame` of `src` as a PNG with nothing but its pixels."""
    run(["ffmpeg", "-hide_banner", "-nostdin", "-y", "-i", str(src), "-vf",
         f"select=eq(n\\,{int(frame)})", "-frames:v", "1", *presets.STRIP, *presets.BITEXACT, str(out)])
    left = meta.check(out)
    if left:
        raise RuntimeError(f"encode: poster {out} carries {left}")


def prores(src, out, title, licence):
    run(["ffmpeg", "-hide_banner", "-nostdin", "-y", "-i", str(src), *presets.prores4444(),
         *presets.STRIP, *meta.tags(title, licence, "mov"), str(out)])
    clean.clean(out)
    left = meta.check(out)
    if left:
        raise RuntimeError(f"encode: {Path(out).name} still carries {left}")
