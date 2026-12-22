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

"""The menu on a terminal through curses: the brand colours on a terminal
of 256 (cyan #66FFFF for the selection, teal #2E5C5C for the frames, on
ink), 8 colours where that is all there is, and reverse and bold on a
monochrome one; the screen is drawn again at every key and every resize."""

import locale
import os

from . import config_path, load, run_tool, save, seed
from .catalogue import cargo_needs, nix_profiles, read_capsules, version
from .model import Model
from .view import render

# 256-colour indices nearest the brand: 87 is #5FFFFF (cyan #66FFFF), 23 is
# #005F5F (teal #2E5C5C), 234 is #1C1C1C (ink).
INK, CYAN, TEAL, TEXT, DIM, AMBER, GREEN, RED = 234, 87, 23, 252, 244, 179, 114, 174
STYLES_256 = {
    "": (TEXT, INK), "header": (TEXT, TEAL), "header_dirty": (AMBER, TEAL), "brand": (CYAN, TEAL),
    "frame": (TEAL, INK), "frame_on": (CYAN, INK), "title": (DIM, INK), "title_on": (CYAN, INK),
    "sel": (INK, CYAN), "sel_dim": (CYAN, TEAL), "on": (CYAN, INK), "locked": (DIM, INK),
    "heading": (AMBER, INK), "dim": (DIM, INK), "help_title": (CYAN, INK), "help_key": (TEXT, INK),
    "status": (TEXT, INK), "search": (CYAN, INK), "footer": (DIM, INK), "key": (CYAN, INK),
    "overlay": (TEXT, TEAL), "diff_add": (GREEN, TEAL), "diff_del": (RED, TEAL),
}

# The same styles on a terminal of 8 colours.
STYLES_8 = {
    "": ("WHITE", "BLACK"), "header": ("BLACK", "CYAN"), "header_dirty": ("YELLOW", "BLUE"),
    "brand": ("BLACK", "CYAN"), "frame": ("BLUE", "BLACK"), "frame_on": ("CYAN", "BLACK"),
    "title": ("WHITE", "BLACK"), "title_on": ("CYAN", "BLACK"), "sel": ("BLACK", "CYAN"),
    "sel_dim": ("CYAN", "BLUE"), "on": ("CYAN", "BLACK"), "locked": ("WHITE", "BLACK"),
    "heading": ("YELLOW", "BLACK"), "dim": ("WHITE", "BLACK"), "help_title": ("CYAN", "BLACK"),
    "help_key": ("WHITE", "BLACK"), "status": ("WHITE", "BLACK"), "search": ("CYAN", "BLACK"),
    "footer": ("WHITE", "BLACK"), "key": ("CYAN", "BLACK"), "overlay": ("WHITE", "BLUE"),
    "diff_add": ("GREEN", "BLUE"), "diff_del": ("RED", "BLUE"),
}



def build(root):
    """The model of the tree at `root` and its .nonos-config."""
    choice = load(root)
    meta = read_capsules(root)
    features = [m.feature for m in meta.values() if m.feature]
    profiles = nix_profiles(root)
    by_name = {p[0]: p for p in profiles}

    def reseed(name):
        if name not in by_name:
            seed(choice, root, name)
            return
        kernel = by_name[name][3]
        base = next((k for k in kernel if k.startswith("microkernel-")), "minimal")
        seed(choice, root, base)
        choice.on |= {s for s, m in meta.items() if m.feature in kernel and s in choice_slugs}

    choice_slugs = {s for slugs in choice.areas.values() for s, _ in slugs}
    return Model(choice, meta, cargo_needs(root, features), profiles, version(root), reseed=reseed,
                 profile="custom" if os.path.exists(config_path(root)) else "full")


class CursesCanvas:
    def __init__(self, curses, scr, styles, unicode):
        from .view import ASCII, UNICODE
        self.curses, self.scr, self.styles = curses, scr, styles
        self.h, self.w = scr.getmaxyx()
        self.glyph = UNICODE if unicode else ASCII

    def put(self, y, x, text, style=""):
        if not 0 <= y < self.h or x >= self.w:
            return
        text = text[:self.w - x]
        if y == self.h - 1 and x + len(text) >= self.w:
            text = text[:self.w - x - 1]
        try:
            self.scr.addstr(y, x, text, self.styles.get(style, self.styles.get("", 0)))
        except self.curses.error:
            pass


def palette(curses):
    """The attribute of each style, for the colours this terminal has."""
    mono = {"sel": curses.A_REVERSE, "sel_dim": curses.A_UNDERLINE, "frame_on": curses.A_BOLD,
            "title_on": curses.A_BOLD, "heading": curses.A_BOLD, "dim": curses.A_DIM, "locked": curses.A_DIM,
            "brand": curses.A_BOLD | curses.A_REVERSE, "header": curses.A_REVERSE,
            "header_dirty": curses.A_REVERSE | curses.A_BOLD, "key": curses.A_BOLD, "on": curses.A_BOLD,
            "help_title": curses.A_BOLD, "overlay": curses.A_NORMAL, "diff_add": curses.A_BOLD}
    if not curses.has_colors():
        return mono
    curses.start_color()
    try:
        curses.use_default_colors()
    except curses.error:
        pass
    if curses.COLORS >= 256 and curses.COLOR_PAIRS > len(STYLES_256):
        table = STYLES_256
    else:
        table = {name: tuple(getattr(curses, "COLOR_" + c) for c in pair) for name, pair in STYLES_8.items()}
    out = {}
    for i, (name, (fg, bg)) in enumerate(table.items(), start=1):
        curses.init_pair(i, fg, bg)
        out[name] = curses.color_pair(i) | (curses.A_BOLD if name in ("brand", "sel", "title_on") else 0)
    out["dim"] |= curses.A_DIM if table is not STYLES_256 else 0
    return out


def keyname(curses, ch):
    table = {curses.KEY_UP: "up", curses.KEY_DOWN: "down", curses.KEY_LEFT: "left", curses.KEY_RIGHT: "right",
             curses.KEY_PPAGE: "pgup", curses.KEY_NPAGE: "pgdn", curses.KEY_ENTER: "enter", 10: "enter",
             13: "enter", 9: "tab", 27: "esc", 32: "space", curses.KEY_BACKSPACE: "backspace",
             127: "backspace", 8: "backspace"}
    if ch in table:
        return table[ch]
    return chr(ch) if 32 < ch < 127 else None


def run(root, model=None):
    """The menu on this terminal; True when it saved."""
    import curses
    locale.setlocale(locale.LC_ALL, "")
    os.environ.setdefault("ESCDELAY", "25")
    unicode = (locale.getpreferredencoding(False) or "").lower().replace("-", "") == "utf8"
    m = model or build(root)
    saved = False

    def loop(scr):
        nonlocal saved
        curses.curs_set(0)
        scr.keypad(True)
        styles = palette(curses)
        scr.bkgd(" ", styles.get("", 0))
        while True:
            scr.erase()
            cv = CursesCanvas(curses, scr, styles, unicode)
            if cv.w < 60 or cv.h < 16:
                cv.put(0, 0, "make menu needs 60x16 at least; this is " f"{cv.w}x{cv.h}")
            else:
                render(cv, m)
            scr.refresh()
            ch = scr.getch()
            if ch == curses.KEY_RESIZE:
                continue
            k = keyname(curses, ch)
            if k is None:
                continue
            done = m.key(k)
            if done in ("save", "save-quit"):
                save(m.c, root)
                m.mark_saved()
                saved = True
                if done == "save-quit":
                    return
            elif done == "quit":
                return

    curses.wrapper(loop)
    return saved


__all__ = ["build", "run", "run_tool"]
