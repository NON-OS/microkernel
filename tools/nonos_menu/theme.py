# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The colours of each role: the brand colours in 24 bits, the closest of 256,
or the 16 of the terminal, and bold, underline and reverse alone where there
is no colour. With 24 bits or 256 the menu paints its own background, so it
reads the same on a dark and on a light terminal; with fewer it keeps the
background of the terminal."""

import os
import sys

# name: (red, green, blue), its place among the 256
COLOURS = {
    "ink": ((0x0A, 0x0B, 0x0D), 232), "paper": ((0xF2, 0xF3, 0xF7), 255), "cyan": ((0x66, 0xFF, 0xFF), 87),
    "teal": ((0x2E, 0x5C, 0x5C), 23), "amber": ((0xFF, 0xB5, 0x47), 215),
    # ink and paper mixed, for what comes second
    "ash": ((0x9C, 0xA1, 0xA9), 247), "slate": ((0x4C, 0x52, 0x5A), 240), "mist": ((0xCF, 0xDE, 0xDE), 252),
}
BOLD = 1
# role: (foreground, background, attributes)
DARK = {
    "text": ("paper", "ink", 0), "dim": ("ash", "ink", 0), "title": ("paper", "ink", BOLD), "accent": ("cyan", "ink", 0),
    "rule": ("teal", "ink", 0), "tab": ("cyan", "ink", BOLD), "key": ("cyan", "ink", BOLD), "danger": ("amber", "ink", BOLD),
    "text+": ("paper", "teal", 0), "dim+": ("mist", "teal", 0), "title+": ("paper", "teal", BOLD),
    "accent+": ("cyan", "teal", 0), "key+": ("cyan", "teal", BOLD), "danger+": ("ink", "amber", BOLD),
}
LIGHT = dict(DARK, **{
    "text": ("ink", "paper", 0), "dim": ("slate", "paper", 0), "title": ("ink", "paper", BOLD), "accent": ("teal", "paper", BOLD),
    "rule": ("teal", "paper", 0), "tab": ("teal", "paper", BOLD), "key": ("teal", "paper", BOLD), "danger": ("ink", "amber", BOLD),
})
# role: the SGR numbers with the 16 colours of the terminal, then with none
FEW = {
    "text": ("", ""), "dim": ("", ""), "title": ("1", "1"), "accent": ("36", ""), "rule": ("36", ""), "tab": ("1;36", "1"),
    "key": ("1;36", "1"), "danger": ("1;33", "1;4"), "text+": ("7", "7"), "dim+": ("7", "7"), "title+": ("1;7", "1;7"),
    "accent+": ("7", "7"), "key+": ("1;7", "1;7"), "danger+": ("1;7", "1;4;7"),
}
FEW_LIGHT = dict(FEW, danger=("1;30;43", "1;4"))


def depth(env):
    """24, 256, 16 or 0: how many colours the environment says there are."""
    term = env.get("TERM", "")
    if env.get("NO_COLOR") or term.startswith("vt"):
        return 0
    if env.get("COLORTERM", "").lower() in ("truecolor", "24bit") or term.endswith("-direct"):
        return 24
    return 256 if "256" in term else 16


def light(env):
    """Whether the terminal is a light one: NONOS_MENU_THEME, or COLORFGBG."""
    asked = env.get("NONOS_MENU_THEME", "")
    if asked in ("light", "dark"):
        return asked == "light"
    return env.get("COLORFGBG", "").rsplit(";", 1)[-1] in ("7", "15")


def ascii_only(env, platform=sys.platform):
    """Whether to keep to ASCII: NONOS_MENU_ASCII, a console with few glyphs,
    or a locale that is not UTF-8."""
    if env.get("NONOS_MENU_ASCII"):
        return True
    if env.get("TERM", "") == "linux" or env.get("TERM", "").startswith("vt"):
        return True
    name = env.get("LC_ALL") or env.get("LC_CTYPE") or env.get("LANG") or ("UTF-8" if platform == "darwin" else "")
    return "utf8" not in name.lower().replace("-", "")


class Theme:
    def __init__(self, colours=24, is_light=False):
        self.colours, self.light = colours, is_light
        self.codes = {role: self._code(role) for role in DARK}

    @classmethod
    def of(cls, env=None):
        env = os.environ if env is None else env
        return cls(depth(env), light(env))

    def _code(self, role):
        if self.colours < 256 and self.colours != 24:
            few = (FEW_LIGHT if self.light else FEW)[role][0 if self.colours else 1]
            return "\x1b[0" + (";" + few if few else "") + "m"
        fg, bg, attrs = (LIGHT if self.light else DARK)[role]
        out = ["0"] + (["1"] if attrs & BOLD else [])
        for base, name in ((38, fg), (48, bg)):
            rgb, near = COLOURS[name]
            out += [str(base), "5", str(near)] if self.colours == 256 else [str(base), "2", *map(str, rgb)]
        return "\x1b[" + ";".join(out) + "m"

    def rgb(self, role):
        """(foreground, background, bold) in 24 bits, for a picture of a screen."""
        fg, bg, attrs = (LIGHT if self.light else DARK)[role]
        return COLOURS[fg][0], COLOURS[bg][0], bool(attrs & BOLD)
