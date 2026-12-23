# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""How a canvas reaches the terminal, one way of three: `pictures`, the cells
over real pictures; `plain`, the same picture drawn with the cells; `bare`,
the words alone on the background of the terminal."""

import base64

from . import pictures

WAYS = ("pictures", "plain", "bare")
ART, TONES, TITLES = 7001, {"band": 7002, "panel": 7003}, 7100      # the numbers of our pictures
APC, ST = "\x1b_G", "\x1b\\"


def behind(cv, theme):
    """The picture of a page, or "" where it is not drawn: a light page is flat."""
    return cv.art if theme.painted and not theme.light and pictures.there(cv.art) else ""


def rows(cv, theme, way):
    """Each row of the canvas as one string of escape codes and text."""
    if way != "pictures":
        cv.flat()
    name = behind(cv, theme) if way == "plain" else ""
    art = pictures.cells(name, cv.w, cv.h) if name else None
    page, out = theme.of["page"], []
    for y, row in enumerate(cv.cells):
        line, last = [], None
        spans = [t for t in cv.tones if t[2] <= y < t[2] + t[4]]
        for x, (ch, role, bold) in enumerate(row):
            tones = [t[0] for t in spans if t[1] <= x < t[1] + t[3]]
            if way == "bare" or not theme.painted:
                code = theme.few(role, bold, tones)
            elif way == "pictures":
                code = theme.code(theme.of[role], None, bold)
            elif art is None:
                code = theme.code(theme.of[role], theme.mix(page, tones), bold)
            elif ch == " ":
                ch, a, b, _ = art[y][x]
                code = theme.code(theme.mix(a, tones), theme.mix(b, tones), False)
            else:
                code = theme.code(theme.of[role], theme.mix(art[y][x][3], tones), bold)
            if code != last:
                line.append(code)
                last = code
            line.append(ch)
        out.append("".join(line))
    return out


def send(number, data):
    """The sequences that hand a picture to the terminal, in pieces it takes."""
    text, out = base64.standard_b64encode(data).decode(), []
    for at in range(0, len(text), 4096):
        more = int(at + 4096 < len(text))
        head = f"a=t,f=100,i={number},q=2,m={more}" if at == 0 else f"q=2,m={more}"
        out.append(f"{APC}{head};{text[at:at + 4096]}{ST}")
    return "".join(out)


def place(number, spot, column, row, **more):
    """Show picture `number` with its corner at a cell, under the text."""
    words = "".join(f",{k}={v}" for k, v in more.items())
    return f"\x1b[{row + 1};{column + 1}H{APC}a=p,i={number},p={spot},C=1,q=2{words}{ST}"


def drop(numbers):
    """Take pictures off the screen and out of the memory of the terminal."""
    return "".join(f"{APC}a=d,d=I,i={n},q=2{ST}" for n in numbers)


def placements(cv, theme, cell):
    """[(number, the picture as a function, the place sequence)] of a page."""
    out, page = [], theme.of["page"]
    art = behind(cv, theme)
    if art:
        data = pictures.read(art)
        x, y, w, h = pictures.shown(*pictures.size(data), cv.w * cell[0], cv.h * cell[1])
        out.append((ART, lambda data=data: data, place(ART, 1, 0, 0, x=x, y=y, w=w, h=h, c=cv.w, r=cv.h, z=-9), art))
    else:
        out.append((ART, lambda: pictures.solid(page, 1), place(ART, 1, 0, 0, c=cv.w, r=cv.h, z=-9), "flat"))
    for i, (kind, x, y, w, h) in enumerate(cv.tones):
        rgb, much = theme.of[kind]
        out.append((TONES[kind], lambda rgb=rgb, much=much: pictures.solid(rgb, much),
                    place(TONES[kind], 10 + i, x, y, c=w, r=h, z=-8), kind))
    left = []
    for i, t in enumerate(cv.titles):
        data = pictures.title(t.text, t.size, theme.of[t.role])
        if data:
            out.append((TITLES + i, lambda data=data: data, place(TITLES + i, 1, t.x, t.y, r=3, z=-7), (t.text, t.size, t.role)))
        else:
            left.append(t)
    cv.titles = left
    cv.flat()
    return out
