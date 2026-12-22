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

"""tools/nonos-menu [--plain | --capture WxH]: the full-screen menu; with
--plain or no terminal the numbered prompts of tools/nonos-config; with
--capture the first screen as text of that size, without a terminal.

Keys: arrows or hjkl move, Tab steps between the panes, Space turns an item
on or off, Enter opens, / searches every item, d shows the changes from the
saved .nonos-config, u undoes, S saves, ? lists the keys, q quits."""

import os
import sys

from . import TOOL


def plain(root):
    os.execv(os.path.join(root, TOOL), [TOOL])


def capture(root, size):
    from .tui import build
    from .view import TextCanvas, render
    w, h = (int(n) for n in size.lower().split("x"))
    cv = TextCanvas(w, h)
    render(cv, build(root))
    sys.stdout.write("\n".join(cv.lines()) + "\n")


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    root = os.getcwd()
    if argv[:1] == ["--capture"]:
        if len(argv) != 2:
            print(__doc__, file=sys.stderr)
            return 2
        capture(root, argv[1])
        return 0
    if argv == ["--plain"] or not (sys.stdin.isatty() and sys.stdout.isatty()) or os.environ.get("TERM") in (None, "", "dumb"):
        plain(root)
    try:
        import curses
    except ImportError:
        plain(root)
    from .tui import run
    try:
        saved = run(root)
    except curses.error:
        plain(root)
    print(".nonos-config saved" if saved else ".nonos-config left as it was")
    return 0


if __name__ == "__main__":
    sys.exit(main())
