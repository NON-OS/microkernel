# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""The screen of the menu, drawn onto a canvas: a header with the name, the
profile and a live summary, the sections on the left, the items in the
middle, the help of the selected item on the right, a status line and the
keys at the foot, and the overlays above them. A canvas is a grid of cells
with a style each: tui.py gives one over curses, TextCanvas one of plain
text, which the screenshot tests compare with their golden files."""

import textwrap

UNICODE = {"h": "\u2500", "v": "\u2502", "tl": "\u250c", "tr": "\u2510", "bl": "\u2514", "br": "\u2518",
           "name": "N\u00d8NOS", "on": "\u25cf", "off": "\u25cb", "lock": "\u25a0", "more": "\u2026"}
ASCII = {"h": "-", "v": "|", "tl": "+", "tr": "+", "bl": "+", "br": "+",
         "name": "NONOS", "on": "*", "off": "o", "lock": "#", "more": "~"}

# Most needed first: a narrow footer keeps the first that fit.
KEYS = (("Space", "toggle"), ("/", "search"), ("S", "save"), ("q", "quit"), ("?", "keys"), ("Tab", "pane"),
        ("d", "diff"), ("u", "undo"), ("\u2191\u2193/jk", "move"), ("Enter", "open"))
HELP = (
    ("Up, Down, j, k", "move in the pane that has the focus"),
    ("Left, Right, h, l", "the sections, the items"),
    ("Tab", "sections, items, help, in turn"),
    ("Space", "turn the item on or off, or step its value"),
    ("Enter", "open a section; on an item, as Space"),
    ("/", "search every item as you type; Enter keeps the matches, Esc ends"),
    ("d", "what differs from the saved .nonos-config"),
    ("u", "undo the last change"),
    ("S", "save, through tools/nonos-config"),
    ("q", "quit; with unsaved changes it asks first"),
    ("?", "this list; any key closes it"),
)


class TextCanvas:
    """A grid of characters with a style per cell, for tests and captures."""

    def __init__(self, w, h, ascii=False):
        self.w, self.h = w, h
        self.glyph = ASCII if ascii else UNICODE
        self.cells = [[" "] * w for _ in range(h)]
        self.styles = [[""] * w for _ in range(h)]

    def put(self, y, x, text, style=""):
        if not 0 <= y < self.h:
            return
        for i, ch in enumerate(text):
            if 0 <= x + i < self.w:
                self.cells[y][x + i] = ch
                self.styles[y][x + i] = style

    def lines(self):
        return ["".join(row).rstrip() for row in self.cells]


def clip(text, width, more):
    if width <= 0:
        return ""
    return text if len(text) <= width else text[:max(0, width - 1)] + more


def frame(cv, y, x, h, w, title, active):
    g = cv.glyph
    style = "frame_on" if active else "frame"
    cv.put(y, x, g["tl"] + g["h"] * (w - 2) + g["tr"], style)
    for r in range(y + 1, y + h - 1):
        cv.put(r, x, g["v"], style)
        cv.put(r, x + w - 1, g["v"], style)
    cv.put(y + h - 1, x, g["bl"] + g["h"] * (w - 2) + g["br"], style)
    if title:
        cv.put(y, x + 2, " " + clip(title, w - 6, g["more"]) + " ", "title_on" if active else "title")


def layout(w, h):
    side = 26 if w >= 120 else 20
    helpw = max(30, int(w * 0.34))
    listw = w - side - helpw
    return side, listw, helpw, 1, h - 3


def header(cv, m):
    on, total, changed = m.summary()
    left = f" {cv.glyph['name']} {m.version}".rstrip()
    parts = [f"profile {m.profile}", f"{on} of {total} capsules on",
             f"{changed} unsaved change{'s' if changed != 1 else ''}" if changed else "saved"]
    cv.put(0, 0, " " * cv.w, "header")
    cv.put(0, 0, left, "brand")
    rest = "   " + "  \u00b7  ".join(parts) if cv.glyph is UNICODE else "   " + "  |  ".join(parts)
    cv.put(0, len(left), clip(rest, cv.w - len(left) - 1, cv.glyph["more"]), "header_dirty" if changed else "header")


def sidebar(cv, m, x, y, w, h):
    frame(cv, y, x, h, w, "Sections", m.focus == "side")
    for i, (name, items) in enumerate(m.sections):
        r = y + 1 + i
        if r >= y + h - 1:
            break
        caps = [it for it in items if it.kind == "capsule"]
        count = f"{sum(1 for it in caps if it.key in m.c.on)}/{len(caps)}" if caps else ""
        if len(name) + len(count) + 1 > w - 4:
            count = ""
        text = clip(name, w - 4 - len(count) - 1, cv.glyph["more"])
        line = " " + text.ljust(w - 4 - len(count)) + count + " "
        sel = i == m.section and m.query is None
        style = ("sel" if m.focus == "side" else "sel_dim") if sel else ""
        cv.put(r, x + 1, line[:w - 2], style)


def item_line(cv, m, it, width):
    g = cv.glyph
    if it.kind == "heading":
        return clip(" " + it.label, width, g["more"]), "heading"
    state = m.state(it)
    mark = {"on": g["on"], "off": g["off"], "locked": g["lock"]}.get(state, " ")
    label = it.label if m.query is None else f"{it.label}  ({it.section})"
    right = state if it.kind in ("choice",) else ("locked" if state == "locked" else "")
    body = f" {mark} {label}" if it.kind in ("capsule", "switch", "dev") else f"   {label}"
    room = width - len(right) - 2
    return clip(body, room, g["more"]).ljust(room) + right + " ", {"on": "on", "locked": "locked"}.get(state, "")


def item_list(cv, m, x, y, w, h):
    title = m.name() if m.query is None else f"Search: {m.query}" + ("_" if m.typing else "")
    items = m.items()
    title += f"  ({len(items)})" if m.query is not None else ""
    frame(cv, y, x, h, w, title, m.focus == "list")
    rows = h - 2
    if not items:
        cv.put(y + 1, x + 2, clip("nothing matches", w - 4, cv.glyph["more"]), "dim")
        return
    cur = min(m.cursor.get(m._key(), 0), len(items) - 1)
    top = max(0, min(cur - rows // 2, len(items) - rows))
    for i, it in enumerate(items[top:top + rows]):
        text, style = item_line(cv, m, it, w - 2)
        if top + i == cur:
            style = "sel" if m.focus == "list" else "sel_dim"
        cv.put(y + 1 + i, x + 1, text, style)
    if top > 0:
        cv.put(y, x + w - 3, cv.glyph["more"], "frame")
    if top + rows < len(items):
        cv.put(y + h - 1, x + w - 3, cv.glyph["more"], "frame")


def help_lines(m, width):
    it = m.current()
    if it is None:
        return []
    out = [(it.label, "help_title")]
    if it.kind in ("capsule", "choice", "switch", "dev"):
        out.append((f"now: {m.state(it)}", "dim"))
    out.append(("", ""))
    prose = [t for label, t in it.help if not label]
    fields = [(label, t) for label, t in it.help if label]
    for text in prose:
        out += [(line, "") for line in textwrap.wrap(text, width, break_long_words=False)]
        out.append(("", ""))
    for label, text in fields:
        wrapped = textwrap.wrap(f"{label}: {text}", width, break_long_words=False,
                                subsequent_indent="  ") or [""]
        out += [(line, "help_key" if i == 0 else "") for i, line in enumerate(wrapped)]
    if it.kind == "capsule":
        by = m.needed_by(it.key) if it.key in m.c.on else []
        if by:
            out += [(line, "help_key" if i == 0 else "") for i, line in
                    enumerate(textwrap.wrap("Needed by: " + ", ".join(by), width, subsequent_indent="  "))]
    return out


def help_pane(cv, m, x, y, w, h):
    frame(cv, y, x, h, w, "Help", m.focus == "help")
    lines = help_lines(m, w - 4)
    top = min(m.help_top, max(0, len(lines) - (h - 2)))
    for i, (line, style) in enumerate(lines[top:top + h - 2]):
        cv.put(y + 1 + i, x + 2, clip(line, w - 4, cv.glyph["more"]), style)


def status(cv, m, y):
    cv.put(y, 0, " " * cv.w, "status")
    if m.typing:
        text = f" /{m.query}"
        cv.put(y, 0, text, "search")
        cv.put(y, len(text), "_", "search")
        return
    cv.put(y, 1, clip(m.message, cv.w - 2, cv.glyph["more"]), "status")


def footer(cv, y):
    cv.put(y, 0, " " * cv.w, "footer")
    x = 1
    keys = KEYS if cv.glyph is UNICODE else tuple((k.replace("\u2191\u2193", "Up/Dn"), d) for k, d in KEYS)
    for k, d in keys:
        need = len(k) + len(d) + 3
        if x + need > cv.w:
            break
        cv.put(y, x, k, "key")
        cv.put(y, x + len(k) + 1, d, "footer")
        x += need


def box(cv, title, lines, styles=None):
    w = min(cv.w - 4, max(len(title) + 6, max((len(s) for s in lines), default=0) + 4))
    h = min(cv.h - 2, len(lines) + 2)
    y, x = (cv.h - h) // 2, (cv.w - w) // 2
    for r in range(y, y + h):
        cv.put(r, x, " " * w, "overlay")
    frame(cv, y, x, h, w, title, True)
    for i, line in enumerate(lines[:h - 2]):
        cv.put(y + 1 + i, x + 2, clip(line, w - 4, cv.glyph["more"]), (styles or {}).get(i, "overlay"))


def overlay(cv, m):
    if m.overlay == "help":
        width = max(len(k) for k, _ in HELP) + 2
        box(cv, "Keys", [k.ljust(width) + d for k, d in HELP])
    elif m.overlay == "diff":
        lines = m.diff() or ["no changes from the saved .nonos-config"]
        styles = {i: "diff_add" if s.startswith("+") else "diff_del" if s.startswith("-") else "overlay"
                  for i, s in enumerate(lines)}
        box(cv, "Changes from .nonos-config", lines + ["", "any key closes"], styles)
    elif m.overlay == "quit":
        n = len(m.diff())
        box(cv, "Unsaved changes", [f"{n} change{'s' if n != 1 else ''} not saved.", "",
                                    "S  save and quit", "q  quit without saving", "Esc  back"])
    elif isinstance(m.overlay, tuple):
        _, slug, others = m.overlay
        lines = textwrap.wrap(f"{slug} is needed by {', '.join(others)}.", max(30, cv.w // 2 - 4))
        box(cv, "Turn off?", lines + ["", f"y  turn {slug} off, and those", "n  keep it on"])


def render(cv, m):
    side, listw, helpw, top, height = layout(cv.w, cv.h)
    header(cv, m)
    sidebar(cv, m, 0, top, side, height)
    item_list(cv, m, side, top, listw, height)
    help_pane(cv, m, side + listw, top, helpw, height)
    status(cv, m, cv.h - 2)
    footer(cv, cv.h - 1)
    overlay(cv, m)
