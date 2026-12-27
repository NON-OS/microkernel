# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The first question: what a person wants to build, the choice they had
before, and the ones they saved."""

from nonos_config.goals import GOALS, choice_of, has, left_out

from . import Page, Row

EVERYTHING = "Everything"


def answers(app):
    """[(key, name, [line])] of the first page."""
    out = []
    for g in GOALS:
        c = app.goal(g)
        if c is None:
            continue
        lines = [g.about, *g.said, *has(c, app.cat)]
        if g.name == EVERYTHING:
            tests, parts = left_out(app.cat)
            lines = [f"{len(c.on)} parts. It leaves out {len(tests)} tests", f"and {len(parts)} parts that others replace." if parts else "and nothing else."]
        out.append((g.name, g.name, lines))
    if app.saved is not None or app.problems:
        n = len(app.choice.on)
        lines = [f"{n} parts, from {app.file}."] if app.saved else ["A line of the file is wrong. What could", "be read is kept."]
        out.append(("last", "Go on with " + (app.saved.name if app.saved and app.saved.name else "your last one"), lines))
    out.append(("saved", "Open a saved one", ["The ones you gave a name, or a file."]))
    return out


def ready(app):
    """(words, whether they are a warning): whether this computer can build."""
    m = app.machine
    if not m.read:
        return "Looking at this computer", False
    state = m.state("image")
    return {"yes": ("This computer can build it", False), "first": ("This computer can build it", False)}.get(state, ("This computer cannot build it yet", True))


def saved(app):
    rows = [Row("name:" + n, n.replace("-", " ").replace("_", " ").capitalize(), "", f".nonos-configs/{n}.config", "plain", ("load", n))
            for n in app.names]
    rows.append(Row("import", "Open a file", "", "Type its path", "plain", ("do", "import")))
    return Page("Saved ones", rows)


def compare(app):
    """What the choice may be compared with: every goal, and the saved ones."""
    rows = [Row("goal:" + g.name, g.name, "", g.about, "plain", ("against", g.name)) for g in GOALS if app.goal(g)]
    rows += [Row("name:" + n, n, "", f".nonos-configs/{n}.config", "plain", ("against", n)) for n in app.names]
    if app.saved is not None:
        rows.insert(0, Row("last", "The saved one", "", app.file, "plain", ("against", "last")))
    return Page("Compare with", rows)


def label_of(app, change):
    """A difference in the words of the other pages."""
    if change.kind == "component" and change.name in app.cat.metas:
        return app.cat.metas[change.name].label
    return change.label


def difference(app, name, found):
    """The pages of text of a comparison: what is more, less and different here."""
    text = []
    for kind, head in (("add", "Only in yours"), ("remove", "Only in the other"), ("set", "Different")):
        some = [c for c in found if c.change == kind]
        if some:
            text.append((f"{head}, {len(some)}", "paper"))
            if kind == "set":
                text += [(f"{c.name[:1].upper() + c.name[1:]}: {c.now or 'none'}, there {c.was or 'none'}", "soft") for c in some]
            else:
                text.append((", ".join(sorted((label_of(app, c) for c in some), key=str.lower)) + ".", "soft"))
    return Page(f"Beside {name}", text=text or [("They are the same.", "soft")])
