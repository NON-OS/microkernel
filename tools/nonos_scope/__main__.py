# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""nonos-scope: the rights of every program, on the full screen or as text.

usage: nonos-scope [caps | listing PROGRAM [ADDRESS] | graph PROGRAM [ADDRESS]] [--json] [--dump WIDTHxHEIGHT]

caps is the rights of every program; listing is the code of one built
program, at its entry or at ADDRESS (an address or a function name); graph is
the blocks of the function there. On a
terminal it opens the screen; when the output is no terminal it prints the
same facts as plain text, or as JSON with --json. --dump prints the screen as
it is drawn at that size.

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


USAGE = "usage: nonos-scope [caps | listing PROGRAM [ADDRESS] | graph PROGRAM [ADDRESS]] [--json] [--dump WIDTHxHEIGHT]"


def listing_facts(lst):
    """The listing of a program, as data."""
    out = {"program": lst.program.name, "why": list(lst.why) if lst.why else None}
    c = lst.code
    if c is None:
        return out
    out.update({"file": str(c.path), "insns": len(c.insns), "gates": c.found.gates, "complete": not c.found.unknown,
                "functions": [{"name": f.name, "addr": f.addr, "size": f.size, "insns": f.last - f.first,
                               "xrefs": [c.where(a) for a in sorted(c.refs.get(f.addr, []))]} for f in c.funcs],
                "calls": [{"tag": k.name, "call": k.call, "needs": k.right or None, "refused": c.refused(k),
                           "sites": k.sites} for k in c.calls],
                "unknown": [{"addr": s.addr, "why": s.why} for s in c.found.unknown]})
    return out


def listing_text(lst):
    """The listing as lines of text: a head for each function, then its instructions."""
    if lst.code is None:
        return [f"{lst.program.name}  {lst.why[0]}  {lst.why[1]}"]
    from .listing import insn_parts, xrefs_parts
    c, out = lst.code, []
    for kind, v in lst.lines:
        if kind == "gap":
            out.append("")
        elif kind == "head":
            out.append("".join(t for t, _ in [(v.name, ""), (f"  {v.size} bytes  ", "")] + xrefs_parts(c, c.refs.get(v.addr, []))))
        elif kind == "label":
            out.append(f"loc_{v:x}:")
        else:
            out.append(f"{c.insns[v].addr:08x}  " + "".join(t for t, _ in insn_parts(c, v, 8)).rstrip())
    return out


def graph_facts(g):
    """The graph of a function, as data."""
    lay = g.layout
    return {"function": g.func.name, "addr": g.func.addr, "insns": g.func.last - g.func.first,
            "blocks": [{"addr": b.addr, "insns": b.count, "layer": lay.rank[n]} for n, b in enumerate(g.blocks)],
            "edges": [{"from": g.blocks[e.src].addr, "to": g.blocks[e.dst].addr, "taken": e.taken, "loop": e in lay.turned}
                      for e in g.edges],
            "calls": g.calls(), "data": [{"addr": a, "section": s} for a, s in g.data()], "crossings": lay.crossings}


def graph_text(g):
    """The graph as lines of text: each block with its layer and where it leads."""
    out = [f"{g.func.name}  {g.func.size} bytes  {g.func.last - g.func.first} insns  {len(g.blocks)} blocks  {len(g.edges)} edges"]
    for n, b in enumerate(g.blocks):
        to = [f"loc_{g.blocks[e.dst].addr:x}" + (" taken" if e.taken else "") + (" loop" if e in g.layout.turned else "")
              for e in g.edges if e.src == n]
        out.append(f"loc_{b.addr:x}  layer {g.layout.rank[n]}  {b.count} insns" + (f"  -> {', '.join(to)}" if to else ""))
    return out


def dump(app, size):
    m = re.match(r"(\d{2,3})x(\d{2,3})\Z", size or "")
    if not m:
        return None
    cv = Canvas(int(m.group(1)), int(m.group(2)))
    app.size = (cv.w, cv.h)
    screens.draw(cv, app)
    return cv.flat().lines()


def program(tree, word):
    return next((p for p in tree.programs if word in (p.name, p.handle, p.slug)), None)


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv in (["-h"], ["--help"]):
        print(__doc__)
        return 0
    words, size, k = [], None, 0
    while k < len(argv):
        if argv[k] == "--dump" and k + 1 < len(argv):
            size, k = argv[k + 1], k + 2
            continue
        if argv[k] != "--json":
            words.append(argv[k])
        k += 1
    if words[:1] == ["caps"]:
        words = words[1:]
    if words and (words[0] not in ("listing", "graph") or len(words) not in (2, 3)) or "--dump" in argv and size is None:
        print(USAGE, file=sys.stderr)
        return 64
    tree = model.Tree()
    app = Scope(tree)
    if words:
        p = program(tree, words[1])
        if p is None:
            print(f"nonos-scope: no program {words[1]}", file=sys.stderr)
            return 64
        app.open(p)
        if len(words) == 3 and app.listing.code is not None:
            app.listing.jump(words[2], app)
            if app.bad:
                print(f"nonos-scope: {app.message}", file=sys.stderr)
                return 64
        if words[0] == "graph" and app.listing.code is not None:
            app.open_graph()
    if size is not None:
        lines = dump(app, size)
        if lines is None:
            print("nonos-scope: --dump WIDTHxHEIGHT, such as 150x46", file=sys.stderr)
            return 64
        print("\n".join(lines))
        return 0
    if "--json" in argv:
        shown = graph_facts(app.graph) if app.screen == "graph" else listing_facts(app.listing) if words else facts(tree)
        print(json.dumps(shown, indent=1))
        return 0
    if not (sys.stdin.isatty() and sys.stdout.isatty()) or os.environ.get("TERM", "dumb") in ("", "dumb"):
        shown = graph_text(app.graph) if app.screen == "graph" else listing_text(app.listing) if words else text(tree)
        print("\n".join(shown))
        return 0
    return full_screen(tree, app)


def full_screen(tree, app=None):
    """The screen until it is left; :menu opens the pages of the menu, and leaving them comes back."""
    from nonos_menu.theme import ascii_only
    from .loop import Screen, run
    from nonos_config import store
    from . import pages
    app = app or Scope(tree)
    with Screen() as terminal:
        while True:
            opened = run(app, terminal, ascii_only(os.environ))
            if not opened or opened[0] != "menu":
                break
            app.opened = None
            pages.run(app, terminal, ascii_only(os.environ), opened[1])
    shown = store.shown(str(tree.root), app.path or store.saved(str(tree.root)))
    print(f"{shown} was written." if app.written else f"{shown} was not changed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
