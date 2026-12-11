# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Captions in every website language, from i18n keys. A shot in an EDL
names a key (`caption = "media.hero.boot"`); its cue runs from the shot
first frame in the cut to its last (edl.timeline). The strings come from
the website i18n layout, `<folder>/<locale>/media.json`, each a flat map
of dotted key to text under the `media.` namespace; a key missing from a
locale falls back to `en` and is reported, so a release does not ship half
translated without knowing.

vtt() writes the sidecar WebVTT; ass() writes the same cues as an ASS file
for the subtitles filter to burn in, in the plate style: Geist Medium in
the text token on a ground box, flush left on the grid margin, above the
foot of the frame."""

import json
from pathlib import Path

from .brand import load
from .plate import GRID

FALLBACK = "en"
# Geist draws Latin, Greek and Cyrillic; every other script a caption may
# need has its Noto face (SIL OFL), found by libass through fontconfig on
# the host (README: fonts-noto-core and fonts-noto-cjk). Arabic and Persian
# read right to left: libass orders them (fribidi) and shapes them
# (harfbuzz), commands stay left-to-right runs inside, and the caption
# sits on the right margin instead of the left.
SCRIPT_FACE = {"ar": "Noto Sans Arabic", "fa": "Noto Sans Arabic", "he": "Noto Sans Hebrew",
               "hi": "Noto Sans Devanagari", "zh-Hans": "Noto Sans CJK SC", "zh-Hant": "Noto Sans CJK TC",
               "ja": "Noto Sans CJK JP", "ko": "Noto Sans CJK KR"}
RTL = {"ar", "fa", "he"}
NAMESPACE = "media"


def strings(folder):
    """Every locale in `folder`: {locale: {key: text}}."""
    out = {}
    for f in sorted(Path(folder).glob(f"*/{NAMESPACE}.json")):
        out[f.parent.name] = json.loads(f.read_text(encoding="utf-8"))
    if FALLBACK not in out:
        raise ValueError(f"captions: no {FALLBACK}/{NAMESPACE}.json in {folder}")
    return out


def cues(edl, timeline):
    """(first frame, last frame, key) for each captioned shot."""
    out = []
    for shot, (at, n) in zip(edl.get("shot", []), timeline):
        if shot.get("caption"):
            out.append((at, at + n, shot["caption"]))
    return out


def text_of(table, locale, key, missing):
    t = table.get(locale, {}).get(key)
    if t is None:
        missing.append((locale, key))
        t = table[FALLBACK].get(key)
    if t is None:
        raise KeyError(f"captions: no {FALLBACK} text for {key}")
    return t


def stamp(frame, fps, sep="."):
    ms = round(frame * 1000 / fps)
    h, ms = divmod(ms, 3_600_000)
    m, ms = divmod(ms, 60_000)
    s, ms = divmod(ms, 1000)
    return f"{h:02d}:{m:02d}:{s:02d}{sep}{ms:03d}"


def vtt(cue_list, table, locale, fps, missing=None):
    missing = [] if missing is None else missing
    lines = ["WEBVTT", ""]
    for i, (a, b, key) in enumerate(cue_list, 1):
        lines += [str(i), f"{stamp(a, fps)} --> {stamp(b, fps)}", text_of(table, locale, key, missing), ""]
    return "\n".join(lines)


def ass(cue_list, table, locale, fps, size, missing=None):
    """An ASS file of the cues, styled from the brand, for a w x h frame."""
    missing = [] if missing is None else missing
    b = load()
    w, h = size
    px = round(b.sizes["lead"] * 1.25 * min(w, h) / 1080 * 1.4)
    r, g, bl = b.color("text")
    ground = b.color("ground")
    col = lambda rgb, a=0: f"&H{a:02X}{rgb[2]:02X}{rgb[1]:02X}{rgb[0]:02X}"
    k = min(w, h) / 1080
    margin = round(GRID["margin_px"] * 2 * k)
    face = SCRIPT_FACE.get(locale, f"{b.text_family} Medium")
    align = 3 if locale in RTL else 1
    style = (f"Style: Default,{face},{px},{col((r, g, bl))},{col((r, g, bl))},"
             f"{col(ground)},{col(ground, 0x38)},0,0,0,0,100,100,0,0,3,{round(px * 0.4)},0,{align},"
             f"{margin},{margin},{round(120 * k)},1")
    out = ["[Script Info]", "ScriptType: v4.00+", f"PlayResX: {w}", f"PlayResY: {h}",
           "WrapStyle: 0", "ScaledBorderAndShadow: yes", "", "[V4+ Styles]",
           "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, "
           "Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, "
           "Alignment, MarginL, MarginR, MarginV, Encoding", style, "", "[Events]",
           "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text"]
    for a, bb, key in cue_list:
        t = text_of(table, locale, key, missing).replace("\n", "\\N")
        out.append(f"Dialogue: 0,{stamp(a, fps)[1:-1]},{stamp(bb, fps)[1:-1]},Default,,0,0,0,,{t}")
    return "\n".join(out) + "\n"
