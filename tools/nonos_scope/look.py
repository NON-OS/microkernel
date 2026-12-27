# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The colours of the instrument and the escape codes of a row. One accent;
amber for a call the kernel refuses and nothing else. With 256 colours the
nearest of the cube; with 16 or none the terminal's own colours, the cursor
row and the bars reversed, so nothing is told by colour alone."""

from nonos_menu.theme import near

ROLES = {"text": (201, 206, 209), "dim": (115, 124, 129), "white": (255, 255, 255), "accent": (102, 255, 255),
         "amber": (255, 181, 71)}
GROUND = (10, 11, 13)
TONES = {"cursor": (32, 56, 59), "bar": (26, 30, 33)}
FEW = {"accent": "36", "amber": "33", "white": "1"}
# The roles and tones of the pages of the menu that was there, in the colours of this one.
MENU = {"paper": "white", "soft": "text", "mute": "dim", "on": "accent", "weak": "amber", "line": "dim", "track": "dim"}
MENU_TONES = {"band": "cursor", "panel": "bar"}


def code(role, bold, tones, colours):
    """The escape sequence of a cell."""
    role = MENU.get(role, role)
    tones = [MENU_TONES.get(t, t) for t in tones]
    out = ["0"] + ["1"] * bold
    if colours >= 256:
        fg = ROLES.get(role, ROLES["text"])
        bg = TONES[tones[-1]] if tones else GROUND
        if colours >= 2 ** 24:
            out += ["38", "2", *map(str, fg), "48", "2", *map(str, bg)]
        else:
            out += ["38", "5", str(near(fg)), "48", "5", str(near(bg))]
    else:
        if "cursor" in tones or "bar" in tones:
            out.append("7")
        if colours and role in FEW and FEW[role] != "1":
            out.append(FEW[role])
        elif role in ("white", "accent", "amber") and "1" not in out:
            out.append("1")
        if not colours and role == "amber":
            out.append("4")
    return "\x1b[" + ";".join(out) + "m"


def rows(cv, colours):
    """Each row of a canvas as one string: the codes where they change, then the text.
    `colours` is 2**24, 256, 16 or 0."""
    cv.flat()
    out = []
    for y, row in enumerate(cv.cells):
        spans = [t for t in cv.tones if t[2] <= y < t[2] + t[4]]
        line, last = [], None
        for x, (ch, role, bold) in enumerate(row):
            tones = [t[0] for t in spans if t[1] <= x < t[1] + t[3]]
            c = code(role, bold, tones, colours)
            if c != last:
                line.append(c)
                last = c
            line.append(ch)
        out.append("".join(line) + "\x1b[0m")
    return out
