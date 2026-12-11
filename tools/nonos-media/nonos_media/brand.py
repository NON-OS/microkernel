# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The brand as the films use it, read from nonos-brand-spec itself: the
palette, the type ramp and the motion curves and durations. The mark is not
here: it comes from the kit file, as it is (kit.py).
Nothing here restates a value; each one is parsed out of the crate source,
so a token changed there changes every title card at its next render."""

import re
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SPEC = ROOT / "nonos-brand-spec/src"
FONTS = ROOT / "userland/assets/fonts"

_CONST = re.compile(r"pub const ([A-Z0-9_]+): [^=]+ = ([^;]+);")


def consts(name):
    """Every top-level `pub const` of a spec source file, by name, its value
    as written (a number with its underscores gone, or a string)."""
    text = (SPEC / name).read_text(encoding="utf-8")
    text = text.split("pub mod high_contrast")[0]
    out = {}
    for key, raw in _CONST.findall(text):
        raw = raw.strip()
        if raw.startswith('"'):
            out[key] = raw.strip('"')
        elif re.fullmatch(r"\(\s*-?\d+,\s*-?\d+\s*\)", raw):
            out[key] = tuple(int(v) for v in raw.strip("()").split(","))
        elif re.fullmatch(r"-?(0x[0-9A-Fa-f_]+|[0-9_]+)", raw):
            out[key] = int(raw.replace("_", ""), 0)
    return out


def rgb(argb):
    """An 0xAARRGGBB token as (r, g, b)."""
    return ((argb >> 16) & 0xFF, (argb >> 8) & 0xFF, argb & 0xFF)


def hex_rgb(argb):
    return "#%02X%02X%02X" % rgb(argb)


@dataclass(frozen=True)
class Brand:
    colors: dict
    sizes: dict
    text_family: str
    label_family: str
    ratio_milli: int
    tracking_milli: int
    motion: dict

    def color(self, token):
        """A palette token by its crate name (`ground`, `cyan`, `text-2`)."""
        return rgb(self.colors[token])

    def font(self, weight="SemiBold", label=False):
        """The TTF for the text face at `weight`, or the label face."""
        if label:
            return FONTS / "JetBrainsMono-Regular.ttf"
        return FONTS / f"Geist-{weight}.ttf"


def _tokens():
    text = (SPEC / "palette.rs").read_text(encoding="utf-8")
    table = text.split("pub const TOKENS")[1]
    values = consts("palette.rs")
    hc = dict(re.findall(r"pub const ([A-Z0-9_]+): u32 = (0x[0-9A-Fa-f_]+);",
                         text.split("pub mod high_contrast")[1].split("}")[0]))
    out = {}
    for token, ref in re.findall(r'\("([a-z0-9-]+)",\s*([A-Za-z0-9_:]+)\)', table):
        if ref.startswith("high_contrast::"):
            out[token] = int(hc[ref.split("::")[1]].replace("_", ""), 16)
        else:
            out[token] = values[ref]
    return out


def _sizes():
    text = (SPEC / "type_ramp.rs").read_text(encoding="utf-8")
    body = text.split("pub const fn px")[1]
    sizes = {k.lower(): int(v) for k, v in re.findall(r"Step::(\w+) => (\d+)", body)}
    if "body" not in sizes:
        sizes["body"] = consts("type_ramp.rs")["BODY_PX"]
    return sizes


def load():
    """The brand, parsed from the crate as it is on disk now."""
    ramp = consts("type_ramp.rs")
    return Brand(
        colors=_tokens(),
        sizes=_sizes(),
        text_family=ramp["TEXT_FAMILY"],
        label_family=ramp["LABEL_FAMILY"],
        ratio_milli=ramp["RATIO_MILLI"],
        tracking_milli=ramp["LABEL_TRACKING_MILLI"],
        motion=consts("motion.rs"),
    )


def ease(curve, t, one=1024):
    """motion::ease, in the same integer steps: Settle (cubic ease-out),
    Leave (cubic ease-in) or Linear, t from 0 to `one`."""
    t = max(0, min(one, int(t)))
    if curve == "settle":
        d = one - t
        return one - d * d * d // (one * one)
    if curve == "leave":
        return t * t * t // (one * one)
    return t
