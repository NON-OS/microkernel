# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A film storyboard before any take: its shot list with each length (a
card, or a take stretch whose in and out hang from the same step, is known
now; any other is set by its take), the step lines each take shot spans in
its scene script, the caption shown, and every card drawn as a PNG, with a
contact sheet of the lot."""

import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from . import cards, edl
from .brand import load
from .title import Card

SCENES = Path(__file__).resolve().parents[1] / "scenes"


def scene_lines(scene):
    lines = (SCENES / f"{scene}.steps").read_text(encoding="utf-8").splitlines()
    return [l.strip() for l in lines if l.strip() and not l.startswith("#")]


def length(shot):
    """Frames, when the EDL alone fixes them; else None."""
    if "card" in shot or "still" in shot:
        return int(shot["frames"])
    a, b = shot["in"], shot["out"]
    if isinstance(a, int) and isinstance(b, int):
        return b - a
    if str(a).startswith("timer") and str(b).startswith("timer"):
        return offset(b) - offset(a)
    ma, mb = edl.MARK.match(str(a)), edl.MARK.match(str(b))
    if ma and mb and ma["step"] == mb["step"] and ma["nth"] == mb["nth"]:
        return int(mb["off"] or 0) - int(ma["off"] or 0)
    return None


def estimate(shot, fps):
    """Frames a take-set shot is likely to run: the waits it spans, with
    its in and out offsets."""
    waits = sum(float(x.split(":")[1]) for x in span(shot)[:-1] if x.startswith(("wait:", "pause:")))
    return round(waits * fps) + offset(shot["out"]) - offset(shot["in"])


def offset(p):
    """The frame offset a point carries: +F of "@step+F" or "timer+F"."""
    if isinstance(p, int):
        return 0
    m = edl.MARK.match(p) or re.match(r"^timer(?P<off>[+-]\d+)?$", p)
    return int(m["off"] or 0)


def span(shot):
    """The step lines from the in step to the out step of a take shot."""
    steps = scene_lines(shot["master"])

    def at(p):
        if isinstance(p, int):
            return 0
        if str(p).startswith("timer"):
            # Where the clock stops: its stop step, or for a measured stop
            # the first shot: after its start, where the scene expects the
            # screen done.
            t = shot["timer"]
            if str(t.get("stop", "settle")).startswith("@"):
                return at(t["stop"])
            first = at(t["start"])
            later = [i for i, x in enumerate(steps) if i > first and x.startswith("shot:")]
            return later[0] if later else first
        m = edl.MARK.match(p)
        hits = [i for i, s in enumerate(steps) if s.startswith(m["step"])]
        return hits[int(m["nth"] or 1) - 1] if hits else 0

    a, b = at(shot["in"]), at(shot["out"])
    return steps[a:b + 1] if b >= a else steps[a:a + 1]


def still(spec, style, size):
    spec = dict(spec)
    if "measure" in spec:
        spec.pop("measure")
        spec.update(figure="--", source="read at build from the take")
    draw = cards.STYLES[style]
    return draw(Card.of(spec), *size).convert("RGB")


def sheet(images, cols=4, w=480):
    if not images:
        return None
    h = round(w * images[0].height / images[0].width)
    rows = (len(images) + cols - 1) // cols
    out = Image.new("RGB", (cols * w + (cols + 1) * 8, rows * h + (rows + 1) * 8), load().color("rule"))
    for i, im in enumerate(images):
        out.paste(im.resize((w, h)), (8 + (i % cols) * (w + 8), 8 + (i // cols) * (h + 8)))
    return out


def make(film_path, out, strings=None):
    e = edl.load_edl(film_path)
    f = e["film"]
    size, fps = edl.size_of(f["raster"]), f["fps"]
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    rows, shown, total, known = [], [], 0, True
    for i, s in enumerate(e.get("shot", []), 1):
        n = length(s)
        guess = None if n is not None else estimate(s, fps)
        known &= n is not None
        total += (n if n is not None else guess) - (e["shot"][i - 2].get("fade", 0) if i > 1 else 0)
        dur = f"{n / fps:.2f} s" if n is not None else f"about {guess / fps:.1f} s, by take"
        cap = (strings or {}).get(s.get("caption", ""), s.get("caption", ""))
        if "still" in s:
            rows.append(f"| {i} | {dur} | still `{s['still']}` | | {cap} | {s.get('fade', 0)} |")
            continue
        if "card" in s:
            name = f"{f['id']}-{i:02d}.png"
            im = still(s["card"], f.get("style", "plate"), size)
            im.save(out / name)
            shown.append(im)
            what = f"card `{s['card'].get('kind')}`: {s['card'].get('label', '')} {s['card'].get('headline', '')}".strip()
            rows.append(f"| {i} | {dur} | {what} ![]({name}) | | {cap} | {s.get('fade', 0)} |")
        else:
            steps = "<br>".join(f"`{x}`" for x in span(s))
            crop = f" crop {s['crop']}" if s.get("crop") else ""
            rows.append(f"| {i} | {dur} | take `{s['master']}` {s['in']} to {s['out']}{crop} | {steps} | {cap} | "
                        f"{s.get('fade', 0)} |")
    sh = sheet(shown)
    if sh:
        sh.save(out / f"{f['id']}-cards.png")
    head = [f"# {f['id']}: {f['title']}", "",
            f"{f['raster']} at {fps} fps, grade `{f.get('grade')}`, delivered as {', '.join(f.get('deliver', []))}.",
            f"Length {'about ' if not known else ''}{total / fps:.1f} s.",
            "", "| # | Length | Shot | Steps | Caption | Fade |", "|---|---|---|---|---|---|"]
    (out / f"{f['id']}.md").write_text("\n".join(head + rows) + "\n", encoding="utf-8")
    return out / f"{f['id']}.md"
