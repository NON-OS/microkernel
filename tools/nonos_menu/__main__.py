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

"""tools/nonos-menu [--plain]: the full-screen menu, or with --plain or no
terminal the numbered prompts of tools/nonos-config.

Keys: up and down (or k and j) move, Enter opens or turns on and off, space
turns on and off, a turns an area all on, n all off but what is required,
q or Escape goes back; S on the main screen saves and leaves."""

import os
import re
import sys

from . import AREAS, DEV_OPTINS, GPUS, IOMMUS, SMPS, TOOL, load, save, seed

UP, DOWN, ENTER, BACK, SPACE = "up", "down", "enter", "back", "space"


def seeds(root):
    """full, minimal and every microkernel-* profile of Cargo.toml."""
    with open(os.path.join(root, "Cargo.toml"), encoding="utf-8") as f:
        prof = sorted(set(re.findall(r"^(microkernel-[a-z0-9-]+)\s*=", f.read(), re.M)))
    return ["full", "minimal", *prof]


class Menu:
    """The screens and where the cursor is; key() moves it and returns
    "save" or "quit" when the menu should end."""

    def __init__(self, choice, seed_names, reseed):
        self.c = choice
        self.seed_names = seed_names
        self.reseed = reseed
        self.screen = "main"
        self.area = None
        self.at = 0
        self.top = 0

    def rows(self):
        """(label, key) of each row of the screen."""
        c = self.c
        if self.screen == "main":
            out = []
            for a in AREAS:
                slugs = [s for s, _ in c.areas.get(a, [])]
                out.append((f"{a:<26} {len([s for s in slugs if s in c.on]):>3} of {len(slugs)} on", ("area", a)))
            out += [(f"The machine a boot starts     {c.smp or 'default'} CPUs, IOMMU {c.iommu}, {c.gpu}",
                     ("hardware", None)),
                    ("Start again from a seed or profile", ("seeds", None)),
                    (f"Capsule attestation        {'on' if c.attest else 'off'}", ("attest", None)),
                    (f"Kernel self-attestation    {'on' if c.kernel_attest else 'off'}", ("kattest", None)),
                    (f"Anti-rollback index        {c.rollback} (kept)", ("none", None)),
                    ("Save and leave", ("save", None)), ("Leave without saving", ("quit", None))]
            return out
        if self.screen == "hardware":
            return [(f"CPUs for a boot              {c.smp or 'default (nonos-qemu)'}", ("cycle", "smp")),
                    (f"Emulated IOMMU               {c.iommu}", ("cycle", "iommu")),
                    (f"Display                      {c.gpu}", ("cycle", "gpu"))] + [
                    (f"[{'x' if o in c.dev else ' '}] dev opt-in {o:<22} make dev-image only", ("dev", o))
                    for o in DEV_OPTINS]
        if self.screen == "area":
            return [(f"[{'*' if s in c.mandatory else 'x' if s in c.on else ' '}] {s:<22} {f}", ("slug", s))
                    for s, f in c.areas.get(self.area, [])]
        return [(name, ("seed", name)) for name in self.seed_names]

    def title(self):
        if self.screen == "main":
            return "NONOS configuration (.nonos-config)"
        if self.screen == "hardware":
            return ("The machine a boot starts: Enter steps each value; the opt-ins go into "
                    "make dev-image alone, the kernel refuses them in make image")
        if self.screen == "area":
            return f"{self.area}: space turns on and off, a all on, n all off, q back ([*] required)"
        return "Start again from: (Enter picks, q back)"

    def key(self, k):
        rows = self.rows()
        if k == UP:
            self.at = max(0, self.at - 1)
        elif k == DOWN:
            self.at = min(len(rows) - 1, self.at + 1)
        elif k == BACK:
            if self.screen == "main":
                return "quit"
            self.screen, self.at = "main", 0
        elif k == "S" and self.screen == "main":
            return "save"
        elif k in ("a", "n") and self.screen == "area":
            for s, _ in self.c.areas.get(self.area, []):
                if (s in self.c.on) != (k == "a"):
                    self.c.toggle(s)
        elif k in (ENTER, SPACE) and rows:
            what, arg = rows[self.at][1]
            if what == "area":
                self.screen, self.area, self.at = "area", arg, 0
            elif what == "hardware":
                self.screen, self.at = "hardware", 0
            elif what == "cycle":
                values = {"smp": SMPS, "iommu": IOMMUS, "gpu": GPUS}[arg]
                now = getattr(self.c, arg)
                nxt = values[(values.index(now) + 1) % len(values)] if now in values else values[0]
                setattr(self.c, arg, nxt)
            elif what == "dev":
                self.c.dev ^= {arg}
            elif what == "seeds":
                self.screen, self.at = "seeds", 0
            elif what == "attest":
                self.c.attest ^= 1
            elif what == "kattest":
                self.c.kernel_attest ^= 1
            elif what == "slug":
                self.c.toggle(arg)
            elif what == "seed":
                self.reseed(arg)
                self.screen, self.at = "main", 0
            elif what in ("save", "quit"):
                return what
        return None


def curses_key(curses, ch):
    return {curses.KEY_UP: UP, ord("k"): UP, curses.KEY_DOWN: DOWN, ord("j"): DOWN,
            curses.KEY_ENTER: ENTER, 10: ENTER, 13: ENTER, ord(" "): SPACE,
            27: BACK, ord("q"): BACK, curses.KEY_LEFT: BACK}.get(ch, chr(ch) if 0 < ch < 256 else None)


def draw(curses, scr, m):
    scr.erase()
    h, w = scr.getmaxyx()
    rows = m.rows()
    view = max(1, h - 4)
    if m.at < m.top:
        m.top = m.at
    elif m.at >= m.top + view:
        m.top = m.at - view + 1
    scr.addnstr(0, 0, m.title(), w - 1, curses.A_BOLD)
    for i, (label, _) in enumerate(rows[m.top:m.top + view]):
        attr = curses.A_REVERSE if m.top + i == m.at else 0
        scr.addnstr(2 + i, 2, label, w - 3, attr)
    scr.addnstr(h - 1, 0, "arrows or j k move  Enter open  space toggle  q back  S save", w - 1)
    scr.refresh()


def run_curses(m):
    import curses

    def loop(scr):
        curses.curs_set(0)
        scr.keypad(True)
        while True:
            draw(curses, scr, m)
            k = curses_key(curses, scr.getch())
            done = m.key(k) if k else None
            if done:
                return done

    return curses.wrapper(loop)


def plain(root):
    os.execv(os.path.join(root, TOOL), [TOOL])


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    root = os.getcwd()
    if argv == ["--plain"] or not (sys.stdin.isatty() and sys.stdout.isatty()) or os.environ.get("TERM") in (None, "", "dumb"):
        plain(root)
    choice = load(root)
    m = Menu(choice, seeds(root), lambda name: seed(choice, root, name))
    try:
        import curses
    except ImportError:
        plain(root)
    try:
        done = run_curses(m)
    except curses.error:
        plain(root)
    if done == "save":
        sys.stdout.write(save(choice, root))
    else:
        print(".nonos-config left as it was")
    return 0


if __name__ == "__main__":
    sys.exit(main())
