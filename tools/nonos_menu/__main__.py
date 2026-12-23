# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""nonos-menu: the full-screen menu of make menu.

usage: nonos-menu [--plain]
       nonos-menu --capture WIDTHxHEIGHT [--page PAGE]

--plain asks the choice as numbered questions instead; so does a terminal
without full-screen support (TERM is dumb or unset), or an input or output
that is no terminal. --capture prints one page as text and needs no terminal;
PAGE is start, profile, components, machine, security, review or run.

environment: NO_COLOR for no colour, NONOS_MENU_THEME=light or dark,
             NONOS_MENU_ASCII=1 for plain characters alone
exit status: 0 left, saved or not; 64 a wrong option; 128 and the number of
             the signal when one ended it"""

import os
import re
import sys

from nonos_config import capsules, catalogue, store

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def usage():
    print("\n".join(__doc__.splitlines()[2:4]) + "\n(see --help)", file=sys.stderr)
    return 64


def plain():
    from nonos_config.cli import main as configure
    return configure([])


def capture(size, page):
    """One page as text, with the machine as it is."""
    from .app import PAGES, App
    from .canvas import Canvas
    from .draw import screen
    from .machine import Reader
    from .theme import ascii_only
    m = re.match(r"(\d{1,3})x(\d{1,3})\Z", size)
    names = [p.lower() for p in PAGES]
    if not m or page not in names:
        return usage()
    reader = Reader(ROOT, store.saved(ROOT), lambda: None, ask_flake=False)
    reader.ask()
    reader.thread.join()
    app = App(catalogue.read(ROOT), ROOT, capsules.version(ROOT), refused=reader.refused, machine=lambda: reader.now)
    app.open(names.index(page))
    canvas = Canvas(int(m.group(1)), int(m.group(2)), ascii_only(os.environ))
    screen(canvas, app)
    print("\n".join(canvas.lines()))
    return 0


def full_screen():
    from .app import App
    from .loop import loop
    from .machine import Reader
    from .terminal import Ended, Terminal
    from .theme import Theme, ascii_only
    terminal = Terminal(Theme.of())
    reader = Reader(ROOT, store.saved(ROOT), terminal.wake)
    app = App(catalogue.read(ROOT), ROOT, capsules.version(ROOT), refused=reader.refused, machine=lambda: reader.now)
    app.look = reader.ask
    status = 0
    try:
        with terminal:
            reader.ask()
            loop(app, terminal, ascii_only(os.environ))
    except Ended as e:
        status = 128 + e.number
    except KeyboardInterrupt:
        status = 130
    finally:
        reader.close()
    kept = "holds your choice" if not app.unsaved else "is as it was" if app.saved or app.problems else "is not written"
    print(f"{app.file} {kept}")
    return status


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv in (["-h"], ["--help"]):
        print(__doc__)
        return 0
    if argv[:1] == ["--capture"] and len(argv) in (2, 4) and argv[2:3] in ([], ["--page"]):
        return capture(argv[1], argv[3] if len(argv) == 4 else "start")
    if argv not in ([], ["--plain"]):
        return usage()
    if argv or not (sys.stdin.isatty() and sys.stdout.isatty()) or os.environ.get("TERM", "dumb") in ("", "dumb"):
        return plain()
    try:
        import termios  # noqa: F401
    except ImportError:          # no Unix terminal here
        return plain()
    return full_screen()


if __name__ == "__main__":
    sys.exit(main())
