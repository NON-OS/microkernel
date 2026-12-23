# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every component of the tree in one list, by group and bus: on or off, what
it is, what it needs and what needs it, with search as you type."""

from nonos_config.capabilities import held
from nonos_config.capsules import DRIVERS, OTHER_DRIVERS
from nonos_config.catalogue import GROUPS

from ..ask import Prompt
from ..draw import MARGIN, heading, named, paragraph, scroll_mark

ABOUT = 51                          # the longest sentence a component has (test_capabilities.py)
FILTERS = ("all", "on", "off", "changed")
SAID = {"all": "", "on": "those on", "off": "those off", "changed": "those changed"}
CLOSED = ("Tests and probes",)      # shown closed until opened


def sections(cat):
    """[(title, [slug])]: the groups, the drivers by what they drive."""
    out = []
    for group, title in GROUPS:
        if group != "driver":
            out.append((title, cat.group(group)))
            continue
        by = {}
        for slug in cat.group(group):
            by.setdefault(cat.metas[slug].section, []).append(slug)
        order = list(dict.fromkeys([name for _, name in DRIVERS] + [OTHER_DRIVERS]))
        out += [(name, by[name]) for name in order if name in by]
    return [(title, slugs) for title, slugs in out if slugs]


def base(app):
    """The components the marks of change compare with: the saved ones."""
    return app.saved.on if app.saved else app.choice.on


def found(app):
    """The sections with only what the search and the filter let through."""
    words = app.query.lower().split()
    on, was = app.choice.on, base(app)

    def takes(slug):
        m = app.cat.metas[slug]
        if app.only == "on" and slug not in on or app.only == "off" and slug in on:
            return False
        if app.only == "changed" and (slug in on) == (slug in was):
            return False
        text = f"{slug} {m.handle} {m.feature} {m.about}".lower() if words else ""
        return all(w in text for w in words)
    out = [(title, [s for s in slugs if takes(s)]) for title, slugs in sections(app.cat)]
    return [(title, slugs) for title, slugs in out if slugs]


def closed(app, title):
    """Whether a group is shown as one line. A search and a filter open all."""
    return title in CLOSED and title not in app.opened and not app.query and app.only == "all"


def rows(app):
    """[(title, None), (title, slug) or (title, "")]: headings, components,
    and the one line of a closed group."""
    out = []
    for title, slugs in found(app):
        out.append((title, None))
        out += [(title, "")] if closed(app, title) else [(title, s) for s in slugs]
    return out


def cursor(app, items):
    """The row the keys act on: never a heading."""
    at = app.row("components", len(items))
    if items and items[at][1] is None:
        at += 1
    app.at["components"] = at
    return at


def mark(app, slug):
    if slug in app.cat.mandatory:
        return "◆", "dim"
    return ("●", "accent") if slug in app.choice.on else ("○", "dim")


def draw(cv, app):
    items, wide = rows(app), cv.w >= 110
    said = f"{len(app.choice.on)} of {len(app.cat.metas)} on"
    y = heading(cv, 3, MARGIN, "Components", said)
    x = MARGIN + 13 + len(said) + 3
    if app.query or app.only != "all":
        shown = " ".join(w for w in (f"“{app.query}”" if app.query else "", SAID[app.only]) if w)
        n = sum(len(s) for _, s in found(app))
        cv.line(3, x, [("showing ", "dim"), (shown, "accent"), (f"  {n} found, esc shows all", "dim")], cv.w - x - MARGIN)
    elif wide:
        legend = "● on   ○ off   ◆ required, always on   + − changed"
        cv.put(3, cv.w - MARGIN - len(legend), legend, "dim")
    # The list is as wide as its longest sentence; the groups stand beside it where there is room.
    list_w = min(4 + names_width(app) + ABOUT, cv.w - 2 * MARGIN)
    index_w = 35 if cv.w >= 150 else 0
    list_x = MARGIN + index_w
    detail_w = cv.w - 2 * MARGIN - index_w - list_w - 3 if wide else cv.w - 2 * MARGIN
    room = cv.h - 3 - y if wide else cv.h - 10 - y
    if not items:
        paragraph(cv, y, list_x, "Nothing matches. Escape shows every component again.", cv.w - list_x - MARGIN, "text")
        return
    at = cursor(app, items)
    listing(cv, app, items, at, list_x, y, list_w, room)
    if wide:
        if index_w:
            index(cv, app, items[at][0], y, index_w - 3, cv.h - 4 - y)
        detail(cv, app, items[at][1], list_x + list_w + 3, y, detail_w, cv.h - 4, True)
    else:
        detail(cv, app, items[at][1], MARGIN, cv.h - 9, detail_w, cv.h - 2, False)


def names_width(app):
    return max(len(s) for s in app.cat.metas) + 1


def listing(cv, app, items, at, x, y, width, room):
    top = app.window("components", at, len(items), room)
    if top == 1:
        top = app.top["components"] = 0        # the first heading is worth its row
    names = names_width(app)
    was = base(app)
    for i, (title, slug) in enumerate(items[top:top + room]):
        row = y + i
        if slug is None:
            cv.put(row, x, title, "accent", width)
            continue
        if not slug:
            slugs = dict(sections(app.cat))[title]
            cv.put(row, x + 4, f"{len(slugs)} components, {sum(1 for s in slugs if s in app.choice.on)} on; enter opens the group", "dim",
                   width - 4)
            if top + i == at:
                cv.select(row, x, width)
            continue
        on = slug in app.choice.on
        if on != (slug in was):
            cv.put(row, x, "+" if on else "−", "key")
        glyph, role = mark(app, slug)
        cv.put(row, x + 2, glyph, role)
        end = cv.put(row, x + 4, slug, "text" if on else "dim", width - 4)
        cv.put(row, max(x + 4 + names, end + 1), app.cat.metas[slug].about, "dim", width - names - 4)
        if top + i == at:
            cv.select(row, x, width)
    scroll_mark(cv, y - 1, x + width, top, room, len(items))


def index(cv, app, here, y, width, room):
    """The groups with how many of each are on, the one in front marked."""
    for i, (title, slugs) in enumerate(sections(app.cat)[:room]):
        on = sum(1 for s in slugs if s in app.choice.on)
        count = f"{on}/{len(slugs)}"
        cv.put(y + i, MARGIN, ("› " if title == here else "  ") + title, "accent" if title == here else "dim", width - len(count) - 1)
        cv.put(y + i, MARGIN + width - len(count), count, "accent" if title == here else "dim")


def with_state(app, need):
    """A need in words, with whether something on meets it."""
    return app.cat.call(need) + ("" if app.cat.gives(need, app.choice.on) else " (is off)")


def detail(cv, app, slug, x, y, width, end, wide):
    if not slug:
        cv.put(y, x, "A closed group", "title")
        paragraph(cv, y + 1, x, "These show that the system works, or measure it. A machine a person uses needs none of them.", width)
        return
    cat, on = app.cat, app.choice.on
    m = cat.metas[slug]
    stop = cv.put(y, x, slug, "title")
    idle = cat.idle(slug, on) if slug in on else None
    word = "required, always on" if slug in cat.mandatory else f"on, but never starts beside {idle}" if idle else "on" if slug in on else "off"
    cv.put(y, stop + 3, word, "accent" if slug in on else "dim")
    y = paragraph(cv, y + 1, x, m.about, width, "text", 6 if wide else 2) + wide
    also, needers = cat.wanted(slug, on), cat.needed_by(slug, on)
    strong, rest = held(m.caps, cat.caps)
    facts = []
    if strong:
        facts.append(("It may", ["! " + strong[0], *strong[1:]], "danger"))
    if rest and wide:
        facts.append(("" if strong else "It may", rest, "text"))
    needs = [(cat.metas[n].handle,) for n in cat.needs[slug]] + list(m.needs)
    if needs:
        facts.append(("Needs", [with_state(app, n) for n in needs], "text"))
    if m.wants:
        facts.append(("Better with", [with_state(app, n) for n in m.wants], "text"))
    if slug not in on and also:
        facts.append(("Turns on", also, "accent"))
    if needers:
        facts.append(("Needed by", needers, "text"))
    if m.dev_only:
        facts.append(("For", ["development images alone; a release never carries it"], "danger"))
    if wide:
        carried = [name for name, *_ in cat.profiles if slug in cat.seed(name)]
        facts += [("In profiles", carried or ["none"], "text"), ("Service", [m.handle or "none"], "dim"),
                  ("Feature", [m.feature], "dim"), ("From", [m.source], "dim")]
    spare = 5 if wide else max(end - y - len(facts), 0)
    for label, names, role in facts:
        lines = named(list(names), width - 13, 1 + spare)
        spare -= 0 if wide else len(lines) - 1
        if y + len(lines) > end:
            return
        cv.put(y, x, label, "dim")
        for line in lines:
            cv.put(y, x + 13, line, role)
            y += 1


def key(app, name):
    items = rows(app)
    if items:
        at = cursor(app, items)
        if name in ("up", "k") and items[at - 1][1] is None:
            if at == 1:
                return True
            app.at["components"] = at - 1          # over the heading
        if app.move("components", name, len(items), 15):
            cursor(app, items)
            return True
        if name in (" ", "enter"):
            if items[at][1]:
                app.turn(items[at][1])
            else:
                app.opened ^= {items[at][0]}
            return True
        if name == "c" and items[at][0] in CLOSED:
            app.opened -= {items[at][0]}
            return True
        if name in ("[", "]"):
            heads = [i for i, (_, s) in enumerate(items) if s is None]
            here = max(i for i in heads if i < at)
            pick = heads.index(here) + (1 if name == "]" else -1)
            app.at["components"] = heads[max(0, min(pick, len(heads) - 1))] + 1
            return True
    if name == "/":
        app.asking = Search(app)
        return True
    if name == "f":
        app.only = FILTERS[(FILTERS.index(app.only) + 1) % len(FILTERS)]
        app.at["components"] = 0
        return True
    if name == "esc" and (app.query or app.only != "all"):
        app.query, app.only = "", "all"
        return True
    return False


class Search(Prompt):
    """Search as it is typed: the list follows each letter."""

    def __init__(self, app):
        super().__init__("Search:", lambda *_: None, app.query)

    def key(self, app, name):
        if name in ("up", "down", "pgup", "pgdn"):
            app.asking = None
            key(app, name)
            return
        super().key(app, name)
        app.query = self.text if name not in ("esc", "ctrl-c") else ""
        app.at["components"] = 0

    def hints(self):
        return [("enter", "go to what is found"), ("esc", "show all"), ("ctrl-u", "empty the line")]


def hints(app):
    wide = [("[ ]", "group")]
    return [("↑↓", "move"), ("space", "on or off"), ("/", "search"), ("f", "filter"), *wide, ("s", "save"), ("u", "undo"),
            ("?", "keys"), ("q", "quit")]
