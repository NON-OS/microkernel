# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""nonos-scope: the rights of every program, on the full screen or as text.

usage: nonos-scope [caps] [--json] [--dump WIDTHxHEIGHT]

On a terminal it opens the screen; when the output is no terminal it prints
the same facts as plain text, or as JSON with --json. --dump prints the
screen as it is drawn at that size.

exit status: 0; 64 a wrong option"""

import json
import os
import re
import sys

from nonos_menu.canvas import Canvas

from . import model, screens
from .app import Scope


def facts(tree):
    """The caps of every program, as data."""
    cols = tree.held()
    return {"version": tree.version, "arch": tree.arch, "rights": [{"name": n, "bit": b.bit_length() - 1, "held_by": tree.count(b)} for n, b in cols],
            "held_by_none": [n for n, _ in tree.none()],
            "programs": [{"name": p.name, "slug": p.slug, "handle": p.handle, "dir": p.dir, "caps": f"{p.required:013x}",
                          "optional": f"{p.optional:013x}", "required_names": tree.names(p.required),
                          "optional_names": tree.names(p.optional), "needs": list(p.needs), "peers": len(p.peers),
                          "built": str(tree.built(p)) if tree.built(p) else None} for p in tree.programs]}


def text(tree):
    cols = tree.held()
    out = ["program                caps           " + " ".join(n.lower() for n, _ in cols)]
    for p in tree.programs:
        out.append(f"{p.name:<22} {p.required:013x}  " + " ".join(p.holds(b) or "-" for _, b in cols))
    return out


def dump(tree, size):
    m = re.match(r"(\d{2,3})x(\d{2,3})\Z", size or "")
    if not m:
        return None
    cv = Canvas(int(m.group(1)), int(m.group(2)))
    screens.draw(cv, Scope(tree))
    return cv.flat().lines()


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv in (["-h"], ["--help"]):
        print(__doc__)
        return 0
    args = [a for a in argv if a not in ("caps", "--json")]
    if args and args[0] != "--dump" or len(args) not in (0, 2):
        print("usage: nonos-scope [caps] [--json] [--dump WIDTHxHEIGHT]", file=sys.stderr)
        return 64
    tree = model.Tree()
    if args:
        lines = dump(tree, args[1])
        if lines is None:
            print("nonos-scope: --dump WIDTHxHEIGHT, such as 150x46", file=sys.stderr)
            return 64
        print("\n".join(lines))
        return 0
    if "--json" in argv:
        print(json.dumps(facts(tree), indent=1))
        return 0
    if not (sys.stdin.isatty() and sys.stdout.isatty()) or os.environ.get("TERM", "dumb") in ("", "dumb"):
        print("\n".join(text(tree)))
        return 0
    return full_screen(tree)


def full_screen(tree):
    """The screen until it is left; :menu opens the menu of make after it."""
    from nonos_menu.theme import ascii_only
    from .loop import Screen, run
    from nonos_config import store
    app = Scope(tree)
    with Screen() as terminal:
        opened = run(app, terminal, ascii_only(os.environ))
    if opened and opened[0] == "menu":
        from nonos_menu.__main__ import full_screen as menu
        return menu()
    shown = store.shown(str(tree.root), app.path or store.saved(str(tree.root)))
    print(f"{shown} was written." if app.written else f"{shown} was not changed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
