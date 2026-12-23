# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The colour of each role, dark and light, in 24 bits, 256 or the 16 of the
terminal, and the escape codes of a row. With 16 colours or none the
background is that of the terminal, and what is selected is reversed."""

import sys

DARK = {"page": (10, 11, 13), "paper": (242, 243, 247), "soft": (214, 218, 224), "dim": (172, 180, 190), "mute": (150, 160, 170),
        "on": (102, 255, 255), "weak": (255, 181, 71), "line": (62, 72, 80), "track": (44, 52, 60),
        "band": ((46, 104, 104), .66), "panel": ((10, 11, 13), .62)}
LIGHT = {"page": (242, 243, 247), "paper": (10, 11, 13), "soft": (32, 36, 42), "dim": (72, 80, 90), "mute": (86, 94, 104),
         "on": (0, 98, 98), "weak": (134, 70, 0), "line": (190, 196, 204), "track": (208, 213, 220),
         "band": ((180, 214, 214), .9), "panel": ((226, 230, 236), .9)}
# With 16 colours; the first for a dark terminal, then a light one.
FEW = {"on": ("36", "36"), "weak": ("33", "33"), "dim": ("", ""), "mute": ("", ""), "line": ("", ""), "track": ("", "")}


def near(rgb):
    """The closest of the 256 colours: a step of the cube or a grey."""
    steps = (0, 95, 135, 175, 215, 255)
    at = [min(range(6), key=lambda i, v=v: abs(steps[i] - v)) for v in rgb]
    cube = tuple(steps[i] for i in at)
    grey = max(0, min(23, round((sum(rgb) / 3 - 8) / 10)))
    off = lambda c: sum((a - b) ** 2 for a, b in zip(c, rgb))
    if off((8 + 10 * grey,) * 3) < off(cube):
        return 232 + grey
    return 16 + 36 * at[0] + 6 * at[1] + at[2]


def ascii_only(env, platform=sys.platform):
    """Whether to keep to ASCII: NONOS_MENU_ASCII, a console with few glyphs,
    or a locale that is not UTF-8."""
    term = env.get("TERM", "")
    if env.get("NONOS_MENU_ASCII") or term == "linux" or term.startswith("vt"):
        return True
    name = env.get("LC_ALL") or env.get("LC_CTYPE") or env.get("LANG") or ("UTF-8" if platform == "darwin" else "")
    return "utf8" not in name.lower().replace("-", "")


class Theme:
    def __init__(self, colours=24, light=False):
        self.colours, self.light = colours, light
        self.of = LIGHT if light else DARK
        self.seen = {}

    @property
    def painted(self):
        """Whether the menu paints its own background."""
        return self.colours >= 24

    def mix(self, rgb, tones):
        for kind in tones:
            over, much = self.of[kind]
            rgb = tuple(round(a * (1 - much) + b * much) for a, b in zip(rgb, over))
        return rgb

    def code(self, fg, bg, bold):
        """The escape code of a cell; `bg` None keeps that of the terminal."""
        key = (fg, bg, bold)
        if key not in self.seen:
            out = ["0"] + ["1"] * bold
            for base, rgb in ((38, fg), (48, bg)):
                if rgb is not None:
                    out += [str(base), "2", *map(str, rgb)] if self.colours == 24 else [str(base), "5", str(near(rgb))]
            if len(self.seen) > 50000:
                self.seen.clear()
            self.seen[key] = "\x1b[" + ";".join(out) + "m"
        return self.seen[key]

    def few(self, role, bold, tones):
        """The same with 16 colours or none."""
        out = ["0"] + ["1"] * bold
        if "band" in tones:
            out.append("7")
        elif self.colours and FEW.get(role, ("",))[0]:
            out.append(FEW[role][self.light])
        elif role == "weak" and not self.colours:
            out.append("4")
        return "\x1b[" + ";".join(out) + "m"
